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
///
/// Pack verbs: `{entity}_{create|list|update|delete}` plus `task_complete` / `habit_complete`.
/// Aliases: `habit_log`, `income_create`, `expense_create`.
/// Shared confirm intents and `other` produce no actions.
/// Tags / people are not REST resources on this server — unmapped.
/// Folders / channels persist through delta-sync (no REST CRUD).
pub fn map_intent_to_actions(result: &NluResult) -> Vec<MappedAction> {
    let (intent, extra_type) = normalize_intent(&result.intent);
    if is_noop(&intent) {
        return vec![];
    }
    let name = slot_string(&result.slots, "NAME")
        .or_else(|| slot_string(&result.slots, "NOTE"))
        .or_else(|| slot_string(&result.slots, "QUERY"))
        .unwrap_or_default();
    let query = slot_string(&result.slots, "QUERY")
        .or_else(|| slot_string(&result.slots, "NAME"))
        .unwrap_or_default();
    let new_name = slot_string(&result.slots, "NEW_NAME").unwrap_or_default();

    let Some((entity, verb)) = split_intent(&intent) else {
        return unknown(result, &query);
    };
    let Some(kind) = entity_kind(entity) else {
        return vec![];
    };

    match verb {
        "create" => {
            let mut fields = extra_slots(&result.slots, &["NAME", "NOTE", "QUERY", "NEW_NAME"]);
            if kind == "transaction" {
                if let Some(amount) = slot_string(&result.slots, "AMOUNT") {
                    fields.insert("amount".into(), amount);
                }
                let txn_type = extra_type
                    .or_else(|| slot_string(&result.slots, "TYPE").map(|t| txn_type(&t)))
                    .unwrap_or_else(|| "expense".into());
                fields.insert("type".into(), txn_type);
            }
            vec![MappedAction {
                op: format!("create_{kind}"),
                name: if kind == "transaction" {
                    slot_string(&result.slots, "NOTE").unwrap_or(name)
                } else {
                    name
                },
                fields,
            }]
        }
        "list" => vec![MappedAction {
            op: format!("list_{}s", kind_plural_stem(kind)),
            name: String::new(),
            fields: BTreeMap::new(),
        }],
        "update" => {
            let mut fields = btreemap("query", query);
            if let Some(note) = slot_string(&result.slots, "NOTE") {
                fields.insert("notes".into(), note);
            }
            vec![MappedAction {
                op: format!("update_{kind}"),
                name: if new_name.is_empty() { name } else { new_name },
                fields,
            }]
        }
        "delete" => vec![MappedAction {
            op: format!("delete_{kind}"),
            name: query,
            fields: BTreeMap::new(),
        }],
        "complete" | "log" => vec![MappedAction {
            op: if kind == "habit" {
                "log_habit".into()
            } else {
                format!("complete_{kind}")
            },
            name: query,
            fields: BTreeMap::new(),
        }],
        _ => unknown(result, &query),
    }
}

pub fn actions_to_openlife_json(actions: &[MappedAction]) -> Value {
    let arr = actions
        .iter()
        .map(|a| {
            let mut obj = json!({ "op": a.op, "name": a.name });
            if let Some(map) = serde_json::to_value(&a.fields)
                .ok()
                .and_then(|v| v.as_object().cloned())
            {
                for (k, v) in map {
                    obj.as_object_mut().unwrap().insert(k, v);
                }
            }
            obj
        })
        .collect::<Vec<_>>();
    json!({ "actions": arr })
}

fn normalize_intent(intent: &str) -> (String, Option<String>) {
    match intent {
        "habit_log" => ("habit_complete".into(), None),
        "income_create" => ("transaction_create".into(), Some("income".into())),
        "expense_create" => ("transaction_create".into(), Some("expense".into())),
        other => (other.to_string(), None),
    }
}

fn is_noop(intent: &str) -> bool {
    matches!(intent, "other" | "confirm_yes" | "confirm_no" | "cancel")
}

fn split_intent(intent: &str) -> Option<(&str, &str)> {
    let idx = intent.rfind('_')?;
    Some((&intent[..idx], &intent[idx + 1..]))
}

fn entity_kind(entity: &str) -> Option<&'static str> {
    match entity {
        "task" => Some("task"),
        "goal" => Some("goal"),
        "project" => Some("project"),
        "habit" => Some("habit"),
        "note" => Some("note"),
        "book" => Some("book"),
        "account" => Some("account"),
        "category" => Some("category"),
        "transaction" => Some("transaction"),
        "budget" => Some("budget"),
        "folder" => Some("folder"),
        "channel" => Some("channel"),
        "tag" | "tags" | "person" | "people" => None,
        _ => None,
    }
}

fn kind_plural_stem(kind: &str) -> &str {
    match kind {
        "category" => "categorie",
        other => other,
    }
}

fn txn_type(raw: &str) -> String {
    let t = raw.to_lowercase();
    if t.contains("income") || t.contains("дохід") || t.contains("доход") {
        "income".into()
    } else {
        "expense".into()
    }
}

fn unknown(result: &NluResult, query: &str) -> Vec<MappedAction> {
    vec![MappedAction {
        op: format!("intent:{}", result.intent),
        name: query.to_string(),
        fields: slots_as_strings(&result.slots),
    }]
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

    fn nlu(intent: &str, slots: &[(&str, &str)]) -> NluResult {
        let mut map = BTreeMap::new();
        for (k, v) in slots {
            map.insert((*k).into(), json!(*v));
        }
        NluResult {
            intent: intent.into(),
            confidence: 0.9,
            slots: map,
            terms: None,
            heard: None,
        }
    }

    #[test]
    fn goal_create_maps() {
        let actions = map_intent_to_actions(&nlu("goal_create", &[("NAME", "пробіжка")]));
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].op, "create_goal");
        assert_eq!(actions[0].name, "пробіжка");
    }

    #[test]
    fn openlife_pack_crud_maps() {
        let cases = [
            ("goal_list", "list_goals"),
            ("goal_delete", "delete_goal"),
            ("project_create", "create_project"),
            ("project_list", "list_projects"),
            ("project_update", "update_project"),
            ("project_delete", "delete_project"),
            ("habit_create", "create_habit"),
            ("habit_list", "list_habits"),
            ("habit_update", "update_habit"),
            ("habit_delete", "delete_habit"),
            ("habit_complete", "log_habit"),
            ("habit_log", "log_habit"),
            ("task_create", "create_task"),
            ("task_list", "list_tasks"),
            ("task_update", "update_task"),
            ("task_delete", "delete_task"),
            ("task_complete", "complete_task"),
            ("note_create", "create_note"),
            ("note_list", "list_notes"),
            ("note_update", "update_note"),
            ("note_delete", "delete_note"),
            ("book_create", "create_book"),
            ("book_list", "list_books"),
            ("account_create", "create_account"),
            ("account_list", "list_accounts"),
            ("category_create", "create_category"),
            ("category_list", "list_categories"),
            ("category_delete", "delete_category"),
            ("transaction_list", "list_transactions"),
            ("book_update", "update_book"),
            ("book_delete", "delete_book"),
            ("account_update", "update_account"),
            ("account_delete", "delete_account"),
            ("category_update", "update_category"),
            ("transaction_create", "create_transaction"),
            ("transaction_update", "update_transaction"),
            ("transaction_delete", "delete_transaction"),
            ("budget_create", "create_budget"),
            ("budget_list", "list_budgets"),
            ("budget_update", "update_budget"),
            ("budget_delete", "delete_budget"),
            ("folder_create", "create_folder"),
            ("folder_list", "list_folders"),
            ("folder_update", "update_folder"),
            ("folder_delete", "delete_folder"),
            ("channel_create", "create_channel"),
            ("channel_list", "list_channels"),
            ("channel_update", "update_channel"),
            ("channel_delete", "delete_channel"),
        ];
        for (intent, op) in cases {
            let actions = map_intent_to_actions(&nlu(
                intent,
                &[("NAME", "x"), ("QUERY", "x"), ("NEW_NAME", "y")],
            ));
            assert_eq!(actions.first().map(|a| a.op.as_str()), Some(op), "{intent}");
        }
    }

    #[test]
    fn income_and_expense_become_transactions() {
        let income = map_intent_to_actions(&nlu(
            "income_create",
            &[("NOTE", "зарплата"), ("AMOUNT", "100")],
        ));
        assert_eq!(income[0].op, "create_transaction");
        assert_eq!(
            income[0].fields.get("type").map(String::as_str),
            Some("income")
        );
        assert_eq!(
            income[0].fields.get("amount").map(String::as_str),
            Some("100")
        );

        let expense = map_intent_to_actions(&nlu(
            "expense_create",
            &[("NOTE", "кава"), ("AMOUNT", "40")],
        ));
        assert_eq!(expense[0].op, "create_transaction");
        assert_eq!(
            expense[0].fields.get("type").map(String::as_str),
            Some("expense")
        );
        assert_eq!(
            expense[0].fields.get("amount").map(String::as_str),
            Some("40")
        );

        let typed = map_intent_to_actions(&nlu(
            "transaction_create",
            &[("NOTE", "кава"), ("AMOUNT", "40"), ("TYPE", "витрата")],
        ));
        assert_eq!(
            typed[0].fields.get("type").map(String::as_str),
            Some("expense")
        );
    }

    #[test]
    fn tags_and_people_have_no_backend() {
        assert!(map_intent_to_actions(&nlu("tag_create", &[("NAME", "робота")])).is_empty());
        assert!(map_intent_to_actions(&nlu("person_create", &[("NAME", "Іван")])).is_empty());
        assert!(map_intent_to_actions(&nlu("people_list", &[])).is_empty());
    }

    #[test]
    fn confirm_and_other_are_noop() {
        assert!(map_intent_to_actions(&nlu("confirm_yes", &[])).is_empty());
        assert!(map_intent_to_actions(&nlu("confirm_no", &[])).is_empty());
        assert!(map_intent_to_actions(&nlu("cancel", &[])).is_empty());
        assert!(map_intent_to_actions(&nlu("other", &[("NAME", "привіт")])).is_empty());
    }
}
