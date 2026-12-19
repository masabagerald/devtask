use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::error::TaskError;
use crate::priority::Priority;
use crate::status::Status;
use crate::task::Task;
use crate::task_list::TaskList;

/// One task, as it appears in an export file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskRecord {
    pub id: u32,
    pub title: String,
    pub priority: Priority,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<NaiveDate>,
}

impl From<&Task> for TaskRecord {
    fn from(task: &Task) -> Self {
        TaskRecord {
            id: task.id(),
            title: task.title().to_string(),
            priority: *task.priority(),
            status: task.status().kind().to_string(),
            blocked_reason: task.status().reason().map(String::from),
            due: task.due(),
        }
    }
}

impl TryFrom<TaskRecord> for Task {
    type Error = TaskError;

    fn try_from(record: TaskRecord) -> Result<Self, Self::Error> {
        let status = Status::from_parts(&record.status, record.blocked_reason)?;
        Task::from_parts(record.id, record.title, record.priority, status, record.due)
    }
}

/// All tasks as pretty-printed JSON.
pub fn to_json(list: &TaskList) -> Result<String, TaskError> {
    let records: Vec<TaskRecord> = list.tasks().iter().map(TaskRecord::from).collect();
    serde_json::to_string_pretty(&records).map_err(|e| TaskError::InvalidJson(e.to_string()))
}

/// Parse and validate tasks from JSON. One invalid task rejects the whole file.
pub fn from_json(text: &str) -> Result<TaskList, TaskError> {
    let records: Vec<TaskRecord> =
        serde_json::from_str(text).map_err(|e| TaskError::InvalidJson(e.to_string()))?;

    let tasks = records
        .into_iter()
        .map(Task::try_from)
        .collect::<Result<Vec<Task>, TaskError>>()?;

    Ok(TaskList::from_tasks(tasks))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_round_trip() {
        let mut list = TaskList::new();
        list.add("Plain todo".into(), Priority::Low).unwrap();
        let id2 = list.add("In progress".into(), Priority::High).unwrap();
        let id3 = list.add("Blocked".into(), Priority::Critical).unwrap();
        list.start_task(id2).unwrap();
        list.set_due(id2, NaiveDate::from_ymd_opt(2026, 12, 15)).unwrap();
        list.block_task(id3, "Waiting on API keys".into()).unwrap();

        let json = to_json(&list).unwrap();
        let loaded = from_json(&json).unwrap();

        assert_eq!(loaded.tasks(), list.tasks());
    }

    #[test]
    fn blank_title_in_file_is_rejected() {
        let json = r#"[{"id": 1, "title": "  ", "priority": "low", "status": "todo"}]"#;
        assert_eq!(from_json(json).unwrap_err(), TaskError::EmptyTitle);
    }

    #[test]
    fn unknown_priority_is_rejected() {
        let json = r#"[{"id": 1, "title": "X", "priority": "urgent", "status": "todo"}]"#;
        assert!(matches!(from_json(json), Err(TaskError::InvalidJson(_))));
    }

    #[test]
    fn blocked_without_reason_is_rejected() {
        let json = r#"[{"id": 1, "title": "X", "priority": "low", "status": "blocked"}]"#;
        assert!(matches!(from_json(json), Err(TaskError::CorruptData(_))));
    }
}