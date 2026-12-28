//! MCP tool names and JSON Schema arguments. No HTTP.

use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    #[serde(rename = "inputSchema")]
    pub input_schema: Value,
}

fn obj(properties: Value, required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": true
    })
}

fn empty() -> Value {
    obj(json!({}), &[])
}

fn id_only() -> Value {
    obj(
        json!({ "id": { "type": "string", "description": "client_id" } }),
        &["id"],
    )
}

/// Stable MCP tool registry (1:1 with REST `/v1`).
pub fn all_tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "list_projects",
            description: "List projects for the authenticated user",
            input_schema: empty(),
        },
        ToolSpec {
            name: "get_project",
            description: "Get a project by client_id",
            input_schema: id_only(),
        },
        ToolSpec {
            name: "create_project",
            description: "Create a project",
            input_schema: obj(
                json!({
                    "name": { "type": "string" },
                    "client_id": { "type": "string" },
                    "icon_name": { "type": "string" },
                    "color_name": { "type": "string" },
                    "notes": { "type": "string" },
                    "is_favorite": { "type": "boolean" },
                    "sort_order": { "type": "integer" }
                }),
                &["name"],
            ),
        },
        ToolSpec {
            name: "update_project",
            description: "Patch a project by client_id",
            input_schema: obj(
                json!({
                    "id": { "type": "string" },
                    "name": { "type": "string" },
                    "icon_name": { "type": "string" },
                    "color_name": { "type": "string" },
                    "notes": { "type": "string" },
                    "is_favorite": { "type": "boolean" },
                    "sort_order": { "type": "integer" },
                    "is_archived": { "type": "boolean" }
                }),
                &["id"],
            ),
        },
        ToolSpec {
            name: "list_tasks",
            description: "List tasks",
            input_schema: empty(),
        },
        ToolSpec {
            name: "get_task",
            description: "Get a task by client_id",
            input_schema: id_only(),
        },
        ToolSpec {
            name: "create_task",
            description: "Create a task",
            input_schema: obj(
                json!({
                    "title": { "type": "string" },
                    "client_id": { "type": "string" },
                    "notes": { "type": "string" },
                    "priority": { "type": "integer" },
                    "due_date": { "type": "string" },
                    "scheduled_date": { "type": "string" },
                    "is_inbox": { "type": "boolean" },
                    "project_client_id": { "type": "string" },
                    "goal_client_id": { "type": "string" }
                }),
                &["title"],
            ),
        },
        ToolSpec {
            name: "update_task",
            description: "Patch a task by client_id",
            input_schema: obj(
                json!({
                    "id": { "type": "string" },
                    "title": { "type": "string" },
                    "notes": { "type": "string" },
                    "priority": { "type": "integer" },
                    "due_date": { "type": "string" },
                    "scheduled_date": { "type": "string" },
                    "is_inbox": { "type": "boolean" },
                    "completed_at": { "type": "string" },
                    "project_client_id": { "type": "string" },
                    "goal_client_id": { "type": "string" }
                }),
                &["id"],
            ),
        },
        ToolSpec {
            name: "complete_task",
            description: "Mark a task complete",
            input_schema: id_only(),
        },
        ToolSpec {
            name: "uncomplete_task",
            description: "Clear a task completed_at",
            input_schema: id_only(),
        },
        ToolSpec {
            name: "list_inbox",
            description: "List inbox tasks",
            input_schema: empty(),
        },
        ToolSpec {
            name: "list_today",
            description: "List tasks scheduled or due today",
            input_schema: empty(),
        },
        ToolSpec {
            name: "list_goals",
            description: "List goals",
            input_schema: empty(),
        },
        ToolSpec {
            name: "get_goal",
            description: "Get a goal by client_id",
            input_schema: id_only(),
        },
        ToolSpec {
            name: "create_goal",
            description: "Create a goal",
            input_schema: obj(
                json!({
                    "name": { "type": "string" },
                    "client_id": { "type": "string" },
                    "notes": { "type": "string" },
                    "status": { "type": "string" },
                    "project_client_id": { "type": "string" }
                }),
                &["name"],
            ),
        },
        ToolSpec {
            name: "update_goal",
            description: "Patch a goal by client_id",
            input_schema: obj(
                json!({
                    "id": { "type": "string" },
                    "name": { "type": "string" },
                    "notes": { "type": "string" },
                    "status": { "type": "string" },
                    "is_archived": { "type": "boolean" }
                }),
                &["id"],
            ),
        },
        ToolSpec {
            name: "add_goal_progress",
            description: "Add a goal progress entry",
            input_schema: obj(
                json!({
                    "id": { "type": "string", "description": "goal client_id" },
                    "value": { "type": "number" },
                    "note": { "type": "string" },
                    "date": { "type": "string" }
                }),
                &["id", "value"],
            ),
        },
        ToolSpec {
            name: "list_goal_progress",
            description: "List progress entries for a goal",
            input_schema: id_only(),
        },
        ToolSpec {
            name: "list_habits",
            description: "List habits",
            input_schema: empty(),
        },
        ToolSpec {
            name: "get_habit",
            description: "Get a habit by client_id",
            input_schema: id_only(),
        },
        ToolSpec {
            name: "create_habit",
            description: "Create a habit",
            input_schema: obj(
                json!({
                    "name": { "type": "string" },
                    "client_id": { "type": "string" },
                    "notes": { "type": "string" },
                    "project_client_id": { "type": "string" },
                    "goal_client_id": { "type": "string" }
                }),
                &["name"],
            ),
        },
        ToolSpec {
            name: "log_habit",
            description: "Upsert a habit log for a calendar day",
            input_schema: obj(
                json!({
                    "id": { "type": "string", "description": "habit client_id" },
                    "date": { "type": "string" },
                    "is_completed": { "type": "boolean" },
                    "value": { "type": "number" }
                }),
                &["id"],
            ),
        },
        ToolSpec {
            name: "list_habits_today",
            description: "List habits for today",
            input_schema: empty(),
        },
        ToolSpec {
            name: "list_habit_entries",
            description: "List habit entries in a date range",
            input_schema: obj(
                json!({
                    "id": { "type": "string" },
                    "from": { "type": "string" },
                    "to": { "type": "string" }
                }),
                &["id"],
            ),
        },
        ToolSpec {
            name: "list_notes",
            description: "List notes",
            input_schema: empty(),
        },
        ToolSpec {
            name: "get_note",
            description: "Get a note by client_id",
            input_schema: id_only(),
        },
        ToolSpec {
            name: "create_note",
            description: "Create a note",
            input_schema: obj(
                json!({
                    "title": { "type": "string" },
                    "content": { "type": "string" },
                    "client_id": { "type": "string" },
                    "is_favorite": { "type": "boolean" },
                    "is_pinned": { "type": "boolean" }
                }),
                &[],
            ),
        },
        ToolSpec {
            name: "update_note",
            description: "Patch a note by client_id",
            input_schema: obj(
                json!({
                    "id": { "type": "string" },
                    "title": { "type": "string" },
                    "content": { "type": "string" },
                    "is_favorite": { "type": "boolean" },
                    "is_pinned": { "type": "boolean" },
                    "is_archived": { "type": "boolean" }
                }),
                &["id"],
            ),
        },
        ToolSpec {
            name: "list_books",
            description: "List finance books",
            input_schema: empty(),
        },
        ToolSpec {
            name: "get_book_summary",
            description: "Get account balances and period totals for a book",
            input_schema: id_only(),
        },
        ToolSpec {
            name: "list_accounts",
            description: "List finance accounts",
            input_schema: empty(),
        },
        ToolSpec {
            name: "list_categories",
            description: "List finance categories",
            input_schema: empty(),
        },
        ToolSpec {
            name: "list_transactions",
            description: "List finance transactions",
            input_schema: obj(
                json!({
                    "book_id": { "type": "string" },
                    "account_id": { "type": "string" },
                    "category_id": { "type": "string" },
                    "type": { "type": "string" },
                    "from": { "type": "string" },
                    "to": { "type": "string" }
                }),
                &[],
            ),
        },
        ToolSpec {
            name: "add_transaction",
            description: "Create a finance transaction (server recalculates balances)",
            input_schema: obj(
                json!({
                    "budget_book_id": { "type": "string" },
                    "account_id": { "type": "string" },
                    "category_id": { "type": "string" },
                    "type": { "type": "string", "description": "income|expense|transfer" },
                    "amount_minor": { "type": "integer" },
                    "currency": { "type": "string" },
                    "note": { "type": "string" },
                    "transaction_date": { "type": "string" },
                    "transfer_account_id": { "type": "string" }
                }),
                &["budget_book_id", "account_id", "type", "amount_minor"],
            ),
        },
        ToolSpec {
            name: "list_budgets",
            description: "List finance budgets",
            input_schema: empty(),
        },
    ]
}

pub fn tool_names() -> Vec<&'static str> {
    all_tools().into_iter().map(|t| t.name).collect()
}
