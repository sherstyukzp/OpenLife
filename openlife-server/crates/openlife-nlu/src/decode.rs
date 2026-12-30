use crate::labels::Labels;
use regex::Regex;
use serde::Serialize;
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NluResult {
    pub intent: String,
    pub confidence: f32,
    pub slots: BTreeMap<String, serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms: Option<BTreeMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heard: Option<String>,
}

#[derive(Debug, Error)]
pub enum NluParseError {
    #[error("empty intent logits")]
    EmptyIntent,
}

pub fn softmax_argmax(logits: &[f32]) -> Result<(usize, f32), NluParseError> {
    if logits.is_empty() {
        return Err(NluParseError::EmptyIntent);
    }
    let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let sum: f32 = logits.iter().map(|x| (x - max).exp()).sum();
    let mut best = 0usize;
    let mut best_prob = 0f32;
    for (i, &x) in logits.iter().enumerate() {
        let p = ((x - max).exp()) / sum;
        if p > best_prob {
            best_prob = p;
            best = i;
        }
    }
    Ok((best, best_prob))
}

/// Decode BIO tags + character offsets into slots (predict.py `parse`).
pub fn slots_from_tags(
    text: &str,
    offsets: &[(u32, u32)],
    tags: &[String],
    labels: &Labels,
) -> BTreeMap<String, serde_json::Value> {
    let mut slots: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    let mut cur: Option<String> = None;
    let mut start: usize = 0;
    let mut end: usize = 0;

    let mut flush = |slot: &str, start: usize, end: usize| {
        let value = text[start..end].trim().to_string();
        if slot == "REF_POINT" || slot == "TIME" {
            if let Some(existing) = slots.get(slot) {
                let mut list = match existing {
                    serde_json::Value::Array(a) => a.clone(),
                    serde_json::Value::String(s) => vec![serde_json::Value::String(s.clone())],
                    _ => vec![existing.clone()],
                };
                list.push(serde_json::Value::String(value));
                slots.insert(slot.to_string(), serde_json::Value::Array(list));
            } else {
                slots.insert(slot.to_string(), serde_json::Value::String(value));
            }
        } else {
            slots.insert(slot.to_string(), serde_json::Value::String(value));
        }
    };

    for ((a, b), tag) in offsets.iter().zip(tags.iter()) {
        if *a == *b {
            continue;
        }
        let slot = tag.strip_prefix("B-").or_else(|| tag.strip_prefix("I-"));
        let slot_name = if tag == "O" {
            None
        } else {
            slot.map(|s| s.to_string())
        };
        let continues = slot_name.as_ref().is_some_and(|s| {
            cur.as_ref() == Some(s) && !tag.starts_with("B-")
        });
        if continues {
            end = *b as usize;
            continue;
        }
        if let Some(ref prev) = cur {
            flush(prev, start, end);
        }
        cur = slot_name;
        start = *a as usize;
        end = *b as usize;
    }
    if let Some(ref prev) = cur {
        flush(prev, start, end);
    }
    let _ = labels;
    slots
}

/// Abbreviation / terms head (format 5+), matching predict.py `read_terms`.
pub fn read_terms(text: &str, term_starts: &BTreeMap<usize, String>) -> (BTreeMap<String, serde_json::Value>, String) {
    let word_re = Regex::new(r"\S+").expect("word regex");
    let mut heard: Vec<String> = Vec::new();
    let mut terms: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut open_term = String::new();
    for cap in word_re.find_iter(text) {
        let word = cap.as_str();
        let start = cap.start();
        let term = term_starts
            .iter()
            .filter(|(pos, _)| **pos <= start && start < word.len() + **pos)
            .max_by_key(|(pos, _)| *pos)
            .map(|(_, t)| t.as_str())
            .unwrap_or("");
        if term.is_empty() {
            heard.push(word.to_string());
        } else if term == open_term {
            if let Some(v) = terms.get_mut(term) {
                if let Some(last) = v.last_mut() {
                    *last = format!("{last} {word}");
                }
            }
        } else {
            heard.push(term.to_string());
            terms.entry(term.to_string()).or_default().push(word.to_string());
        }
        open_term = term.to_string();
    }
    let out_terms: BTreeMap<String, serde_json::Value> = terms
        .into_iter()
        .map(|(k, v)| {
            let val = if v.len() > 1 {
                serde_json::Value::Array(v.into_iter().map(serde_json::Value::String).collect())
            } else {
                serde_json::Value::String(v.into_iter().next().unwrap_or_default())
            };
            (k, val)
        })
        .collect();
    (out_terms, heard.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bio_slots_single_name() {
        let text = "goal: jog";
        let offsets: Vec<(u32, u32)> = vec![
            (0, 4),
            (5, 9),
        ];
        let tags = vec!["O".into(), "B-NAME".into()];
        let labels = Labels {
            intents: vec![],
            tags: vec!["O".into(), "B-NAME".into()],
            terms: vec![],
        };
        let slots = slots_from_tags(text, &offsets, &tags, &labels);
        assert_eq!(
            slots.get("NAME").and_then(|v| v.as_str()),
            Some("jog")
        );
    }
}