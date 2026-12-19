use std::num::ParseIntError;
use thiserror::Error;

use crate::status::Status;

#[derive(Debug, PartialEq, Error)]
pub enum TaskError {
    #[error("Task #{task_id} cannot transition from {from} to {to}")]
    InvalidTransition {
        task_id: u32,
        from: Status,
        to: Status,
    },

    #[error("Task title cannot be empty")]
    EmptyTitle,

    #[error("Task #{0} not found")]
    TaskNotFound(u32),

    #[error("Invalid priority '{0}' (expected low, medium, high or critical)")]
    InvalidPriority(String),

    #[error("Invalid number: {0}")]
    InvalidNumber(#[from] ParseIntError),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Stored data is invalid: {0}")]
    CorruptData(String),

    #[error("Invalid JSON: {0}")]
    InvalidJson(String),
    #[error("Export failed: {0}")]
    Export(String),
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_displays_readable_text() {
        assert_eq!(
            TaskError::TaskNotFound(99).to_string(),
            "Task #99 not found"
        );
    }
}
