use std::fmt;
use std::num::ParseIntError;

use crate::status::Status;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    InvalidTransition {
        task_id: u32,
        from: Status,
        to: Status,
    },
    EmptyTitle,
    TaskNotFound(u32),
    InvalidPriority(String),
    InvalidNumber(ParseIntError),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::InvalidTransition { task_id, from, to } => write!(
                f,
                "Task #{} cannot transition from {} to {}",
                task_id, from, to
            ),
            TaskError::EmptyTitle => write!(f, "Task title cannot be empty"),
            TaskError::TaskNotFound(id) => write!(f, "Task #{} not found", id),
            TaskError::InvalidPriority(input) => write!(
                f,
                "Invalid priority '{}' (expected low, medium, high or critical)",
                input
            ),
            TaskError::InvalidNumber(err) => write!(f, "Invalid number: {}", err),
        } // end match
    } // end fn fmt
} // end impl Display

impl From<ParseIntError> for TaskError {
    fn from(err: ParseIntError) -> Self {
        TaskError::InvalidNumber(err)
    }
}

impl std::error::Error for TaskError {}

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
