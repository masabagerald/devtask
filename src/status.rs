use std::fmt;

use crate::error::TaskError;

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Todo,
    InProgress,
    Completed,
    Blocked { blocked_reason: String },
}

impl Status {
    pub fn can_transition_to(&self, next: &Status) -> bool {
        match (self, next) {
            (Status::Todo, Status::InProgress) => true,
            (Status::Todo, Status::Blocked { .. }) => true,
            (Status::InProgress, Status::Completed) => true,
            (Status::InProgress, Status::Blocked { .. }) => true,
            (Status::Blocked { .. }, Status::InProgress) => true,
            _ => false,
        }
    }
    pub fn label(&self) -> &str {
        match self {
            Status::Todo => "Todo",
            Status::InProgress => "In Progress",
            Status::Completed => "Completed",
            Status::Blocked { .. } => "Blocked",
        }
    }
    pub fn same_kind(&self, other: &Status) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }

    /// The status kind, as stored in the database.
    pub fn kind(&self) -> &'static str {
        match self {
            Status::Todo => "todo",
            Status::InProgress => "in_progress",
            Status::Completed => "completed",
            Status::Blocked { .. } => "blocked",
        }
    }

    /// The block reason, if any.
    pub fn reason(&self) -> Option<&str> {
        match self {
            Status::Blocked { blocked_reason } => Some(blocked_reason),
            _ => None,
        }
    }

    /// Rebuild a Status from its stored parts.
    pub fn from_parts(kind: &str, reason: Option<String>) -> Result<Status, TaskError> {
        match (kind, reason) {
            ("todo", None) => Ok(Status::Todo),
            ("in_progress", None) => Ok(Status::InProgress),
            ("completed", None) => Ok(Status::Completed),
            ("blocked", Some(blocked_reason)) => Ok(Status::Blocked { blocked_reason }),
            (kind, reason) => Err(TaskError::CorruptData(format!(
                "status '{kind}' with reason {reason:?}"
            ))),
        }
    }
}

//Display for Status, in status.rs. A blocked status should show its reason: Blocked: Waiting on API keys. Use a match with write! in each arm. This replaces the status_text logic currently inside summary().

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Status::Blocked { blocked_reason } => write!(f, "Blocked: {}", blocked_reason),
            _ => write!(f, "{}", self.label()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_can_move_to_in_progress() {
        assert!(Status::Todo.can_transition_to(&Status::InProgress));
    }

    #[test]
    fn completed_is_final() {
        assert!(!Status::Completed.can_transition_to(&Status::InProgress));
    }

    #[test]
    fn in_progress_can_move_to_completed() {
        assert!(Status::InProgress.can_transition_to(&Status::Completed));
    }

    #[test]
    fn blocked_can_move_to_in_progress() {
        assert!(
            Status::Blocked {
                blocked_reason: "Waiting for feedback".into()
            }
            .can_transition_to(&Status::InProgress)
        );
    }

    #[test]
    fn todo_cannot_move_to_completed() {
        assert!(!Status::Todo.can_transition_to(&Status::Completed));
    }
    #[test]
    fn todo_can_move_to_blocked() {
        assert!(Status::Todo.can_transition_to(&Status::Blocked {
            blocked_reason: "Waiting for feedback".into()
        }));
    }

    #[test]
    fn blocked_cannot_move_to_completed() {
        assert!(
            !Status::Blocked {
                blocked_reason: "Waiting for feedback".into()
            }
            .can_transition_to(&Status::Completed)
        );
    }

    #[test]
    fn same_status_is_rejected() {
        assert!(!Status::Todo.can_transition_to(&Status::Todo));
    }

    #[test]
    fn status_round_trips_through_parts() {
        let status = Status::Blocked {
            blocked_reason: "Waiting for feedback".into(),
        };
        let kind = status.kind();
        let reason = status.reason().map(|s| s.to_string());
        let rebuilt = Status::from_parts(kind, reason).unwrap();
        assert_eq!(status, rebuilt);
    }

    #[test]
    fn blocked_without_reason_is_corrupt() {
        let result = Status::from_parts("blocked", None);
        assert!(result.is_err());
    }
}
