use crate::decode::NluResult;
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct MappedAction {
    pub op: String,
    pub name: String,
    pub fields: BTreeMap<String, String>,
}

/// Map NLU-Studio OpenLife intents (`goal_create`, `task_list`, …) to wire ops used by chat CRUD.
pub fn map_intent_to_actions(result: &NluResult) -> Vec<MappedAction> {
    let name = slot_string(&result.slots, "NAME")
        .or_else(|| slot_string(&result.slots, "NOTE"))
        .unwrap_or_default();
    let query = slot_string(&result.slots, "NAME").unwrap_or_default();
    match result.intent.as_str() {
        "task_create" => vec![MappedAction {
            op: "create_task".into(),
            name: name.clone(),
            fields: extra_slots(&result.slots, &["NAME"]),
        }],
        "task_complete" => vec![MappedAction {
            op: "complete_task".into(),
            name: query,
            fields: BTreeMap::new(),
        }],
        "task_delete" => vec![MappedAction {
            op: "delete_task".into(),
            name: query,
            fields: BTreeMap::new(),
        }],
        "task_list" => vec![MappedAction {
            op: "list_tasks".into(),
            name: String::new(),
            fields: BTreeMap::new(),
        }],
        "task_update" => vec![MappedAction {
            op: "update_task".into(),
            name: slot_string(&result.slots, "NEW_NAME").unwrap_or_default(),
            fields: btreemap("query", query),
        }],
        "goal_create" => vec![MappedAction {
            op: "create_goal".into(),
            name,
            fields: BTreeMap::new(),
        }],
        "goal_delete" => vec![MappedAction {
            op: "delete_goal".into(),
            name: query,
            fields: BTreeMap::new(),
        }],
        "goal_list" => vec![MappedAction {
            op: "list_goals".into(),
            name: String::new(),
            fields: BTreeMap::new(),
        }],
        "goal_update" => vec![MappedAction {
            op: "update_goal".into(),
            name: slot_string(&result.slots, "NEW_NAME").unwrap_or_default(),
            fields: btreemap("query", query),
        }],
        "project_create" => vec![MappedAction {
            op: "create_project".into(),
            name,
            fields: BTreeMap::new(),
        }],
        "project_list" => vec![MappedAction {
            op: "list_projects".into(),
            name: String::new(),
            fields: BTreeMap::new(),
        }],
        "habit_create" => vec![MappedAction {
            op: "create_habit".into(),
            name,
            fields: BTreeMap::new(),
        }],
        "habit_log" => vec![MappedAction {
            op: "log_habit".into(),
            name: query,
            fields: BTreeMap::new(),
        }],
        "note_create" => vec![MappedAction {
            op: "create_note".into(),
            name,
            fields: BTreeMap::new(),
        }],
        "transaction_create" => {
            let mut fields = extra_slots(&result.slots, &["NAME", "NOTE"]);
            if let Some(amount) = slot_string(&result.slots, "AMOUNT") {
                fields.insert("amount".into(), amount);
            }
            if let Some(kind) = slot_string(&result.slots, "TYPE") {
                fields.insert("type".into(), kind);
            }
            vec![MappedAction {
                op: "create_transaction".into(),
                name: slot_string(&result.slots, "NOTE").unwrap_or(name),
                fields,
            }]
        }
        other => vec![MappedAction {
            op: format!("intent:{other}"),
            name: query,
            fields: slots_as_strings(&result.slots),
        }],
    }
}

pub fn actions_to_openlife_json(actions: &[MappedAction]) -> Value {
    let arr = actions
        .iter()
        .map(|a| {
            let mut obj = json!({ "op": a.op, "name": a.name });
            if let Some(map) = serde_json::to_value(&a.fields).ok().and_then(|v| v.as_object().cloned()) {
                for (k, v) in map {
                    obj.as_object_mut().unwrap().insert(k, v);
                }
            }
            obj
        })
        .collect::<Vec<_>>();
    json!({ "actions": arr })
}

fn slot_string(slots: &BTreeMap<String, Value>, key: &str) -> Option<String> {
    slots.get(key).and_then(|v| match v {
        Value::String(s) => Some(s.clone()),
        Value::Array(a) => a.first().and_then(|x| x.as_str()).map(str::to_string),
        _ => None,
    })
}

fn extra_slots(slots: &BTreeMap<String, Value>, skip: &[&str]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (k, v) in slots {
        if skip.contains(&k.as_str()) {
            continue;
        }
        if let Some(s) = v.as_str() {
            out.insert(k.to_lowercase(), s.to_string());
        }
    }
    out
}

fn slots_as_strings(slots: &BTreeMap<String, Value>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (k, v) in slots {
        if let Some(s) = v.as_str() {
            out.insert(k.clone(), s.to_string());
        }
    }
    out
}

fn btreemap(k: &str, v: String) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    m.insert(k.to_string(), v);
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decode::NluResult;

    #[test]
    fn goal_create_maps() {
        let mut slots = BTreeMap::new();
        slots.insert("NAME".into(), json!("пробіжка"));
        let result = NluResult {
            intent: "goal_create".into(),
            confidence: 0.9,
            slots,
            terms: None,
            heard: None,
        };
        let actions = map_intent_to_actions(&result);
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].op, "create_goal");
        assert_eq!(actions[0].name, "пробіжка");
    }
}