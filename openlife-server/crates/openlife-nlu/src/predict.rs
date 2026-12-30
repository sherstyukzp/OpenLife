use crate::decode::{read_terms, slots_from_tags, softmax_argmax, NluResult};
use crate::labels::Labels;
use crate::pack::CommandPack;
use ort::environment::Environment;
use ort::session::Session;
use ort::value::Tensor;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use thiserror::Error;
use tokenizers::Tokenizer;

fn ort_env() -> &'static Environment {
    static ENV: OnceLock<Environment> = OnceLock::new();
    ENV.get_or_init(|| {
        ort::init()
            .with_name("openlife-nlu")
            .build()
            .expect("onnxruntime environment")
    })
}

#[derive(Debug, Error)]
pub enum PredictError {
    #[error("tokenizer: {0}")]
    Tokenizer(String),
    #[error("onnx: {0}")]
    Onnx(String),
    #[error("decode: {0}")]
    Decode(#[from] crate::decode::NluParseError),
    #[error("pack: {0}")]
    Pack(#[from] crate::pack::PackError),
}

pub struct CommandNlu {
    pack: CommandPack,
    tokenizer: Tokenizer,
    session: Arc<Mutex<Session>>,
    labels: Labels,
}

impl CommandNlu {
    pub fn open(pack: CommandPack) -> Result<Self, PredictError> {
        let tok_path = pack.dir.join("tokenizer.json");
        let tokenizer = Tokenizer::from_file(&tok_path)
            .map_err(|e| PredictError::Tokenizer(e.to_string()))?;
        let model_path = pack.dir.join(crate::pack::MODEL_FILE);
        let mut builder = Session::builder(ort_env()).map_err(|e| PredictError::Onnx(e.to_string()))?;
        let session = builder
            .commit_from_file(&model_path)
            .map_err(|e| PredictError::Onnx(e.to_string()))?;
        let labels = pack.labels.clone();
        Ok(Self {
            pack,
            tokenizer,
            session: Arc::new(Mutex::new(session)),
            labels,
        })
    }

    pub fn open_from_models_root(root: &Path) -> Result<Self, PredictError> {
        let pack = crate::pack::find_latest_command_pack(root)?;
        Self::open(pack)
    }

    pub fn pack(&self) -> &CommandPack {
        &self.pack
    }

    pub fn predict(&self, text: &str) -> Result<NluResult, PredictError> {
        let encoding = self
            .tokenizer
            .encode(text, true)
            .map_err(|e| PredictError::Tokenizer(e.to_string()))?;
        let input_ids: Vec<i64> = encoding.get_ids().iter().map(|&id| id as i64).collect();
        let attention: Vec<i64> = encoding
            .get_attention_mask()
            .iter()
            .map(|&m| m as i64)
            .collect();
        let seq_len = input_ids.len();
        let batch = 1usize;

        let input_ids_tensor = Tensor::from_array(([batch, seq_len], input_ids))
            .map_err(|e| PredictError::Onnx(e.to_string()))?;
        let mask_tensor = Tensor::from_array(([batch, seq_len], attention))
            .map_err(|e| PredictError::Onnx(e.to_string()))?;

        let mut session = self.session.lock().unwrap();
        let outputs = session
            .run(ort::inputs![
                "input_ids" => input_ids_tensor,
                "attention_mask" => mask_tensor,
            ])
            .map_err(|e| PredictError::Onnx(e.to_string()))?;

        let (intent_shape, intent_view) = outputs["intent_logits"]
            .try_extract_tensor::<f32>()
            .map_err(|e| PredictError::Onnx(e.to_string()))?;
        let (slot_shape, slot_view) = outputs["slot_logits"]
            .try_extract_tensor::<f32>()
            .map_err(|e| PredictError::Onnx(e.to_string()))?;

        let _ = intent_shape;
        let (intent_idx, confidence) = softmax_argmax(intent_view)?;
        let intent = self
            .labels
            .intents
            .get(intent_idx)
            .cloned()
            .unwrap_or_else(|| format!("intent_{intent_idx}"));

        let n_tags = self.labels.tag_count();
        let dims: Vec<usize> = slot_shape.iter().map(|&d| d as usize).collect();
        let seq = dims.get(1).copied().unwrap_or(seq_len);
        let width = dims.get(2).copied().unwrap_or(n_tags);

        let offsets: Vec<(u32, u32)> = encoding
            .get_offsets()
            .iter()
            .map(|(a, b)| (*a as u32, *b as u32))
            .collect();

        let mut tags = Vec::with_capacity(seq);
        let mut term_starts: BTreeMap<usize, String> = BTreeMap::new();
        for t in 0..seq.min(offsets.len()) {
            let base = t * width;
            let mut best_tag = 0usize;
            let mut best_val = f32::NEG_INFINITY;
            for c in 0..n_tags.min(width) {
                let v = slot_view[base + c];
                if v > best_val {
                    best_val = v;
                    best_tag = c;
                }
            }
            tags.push(
                self.labels
                    .tags
                    .get(best_tag)
                    .cloned()
                    .unwrap_or_else(|| "O".into()),
            );
            if width > n_tags && !self.labels.terms.is_empty() {
                let mut best_term = 0usize;
                let mut best_tv = f32::NEG_INFINITY;
                for c in n_tags..width {
                    let v = slot_view[base + c];
                    if v > best_tv {
                        best_tv = v;
                        best_term = c - n_tags;
                    }
                }
                if best_term > 0 {
                    if let Some(term) = self.labels.terms.get(best_term) {
                        if offsets[t].0 != offsets[t].1 {
                            term_starts.insert(offsets[t].0 as usize, term.clone());
                        }
                    }
                }
            }
        }

        let slots = slots_from_tags(text, &offsets, &tags, &self.labels);
        let mut result = NluResult {
            intent,
            confidence,
            slots,
            terms: None,
            heard: None,
        };
        if !term_starts.is_empty() {
            let (terms, heard) = read_terms(text, &term_starts);
            if !terms.is_empty() {
                result.terms = Some(terms);
                result.heard = Some(heard);
            }
        }
        Ok(result)
    }
}