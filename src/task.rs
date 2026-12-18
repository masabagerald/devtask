use std::fmt;

use crate::error::TaskError;
use crate::priority::Priority;
use crate::status::Status;
use chrono::NaiveDate;

#[derive(Debug, PartialEq,Clone)]

pub struct Task {
    id: u32,
    title: String,
    priority: Priority,
    status: Status,
    due: Option<NaiveDate>,
}

/// Titles must contain something other than whitespace.
fn validate_title(title: &str) -> Result<(), TaskError> {
    if title.trim().is_empty() {
        return Err(TaskError::EmptyTitle);
    }
    Ok(())
}

impl Task {
    pub fn new(id: u32, title: String, priority: Priority) -> Result<Self, TaskError> {
        validate_title(&title)?;
        Ok(Task {
            id,
            title,
            priority,
            status: Status::Todo,
            due: None,
        })
    }

    /// Rebuild a task loaded from storage.
    pub(crate) fn from_parts(
        id: u32,
        title: String,
        priority: Priority,
        status: Status,
        due: Option<NaiveDate>,
    ) -> Result<Self, TaskError> {
        validate_title(&title)?;
        Ok(Task {
            id,
            title,
            priority,
            status,
            due,
        })
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn priority(&self) -> &Priority {
        &self.priority
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    pub fn due(&self) -> Option<NaiveDate> {
        self.due
    }

    pub fn rename(&mut self, title: String) -> Result<(), TaskError> {
        validate_title(&title)?;
        self.title = title;
        Ok(())
    }

    pub fn set_due(&mut self, due: Option<NaiveDate>) {
        self.due = due;
    }

    pub fn start(&mut self) -> Result<(), TaskError> {
        self.transition_to(Status::InProgress)
    }

    pub fn complete(&mut self) -> Result<(), TaskError> {
        self.transition_to(Status::Completed)
    }

    pub fn block(&mut self, reason: String) -> Result<(), TaskError> {
        self.transition_to(Status::Blocked {
            blocked_reason: reason,
        })
    }

    pub fn short_title(&self, max_chars: usize) -> &str {
        match self.title.char_indices().nth(max_chars) {
            Some((byte_index, _)) => &self.title[..byte_index],
            None => &self.title,
        }
    }

    pub fn is_overdue(&self, today: NaiveDate) -> bool {
        match self.due {
            Some(due) => due < today && self.status != Status::Completed,
            None => false,
        }
    }

    fn transition_to(&mut self, next: Status) -> Result<(), TaskError> {
        if !self.status.can_transition_to(&next) {
            return Err(TaskError::InvalidTransition {
                task_id: self.id,
                from: self.status.clone(),
                to: next,
            });
        }
        self.status = next;
        Ok(())
    }
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "id: {} {} (Priority: {}, {}",
            self.id, self.title, self.priority, self.status
        )?;
        if let Some(due) = self.due {
            write!(f, ", due {due}")?;
        }
        write!(f, ")")
    }
}

pub fn longer_title<'a>(task1: &'a Task, task2: &'a Task) -> &'a str {
    if task1.title.len() >= task2.title.len() {
        &task1.title
    } else {
        &task2.title
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    /*     fn cannot_complete_a_todo_task() {
        let mut task = Task::new(1, "Test".into(), Priority::Low);
        assert!(task.complete().is_err());
    } */
    #[test]
    fn failed_transition_leaves_status_unchanged() {
        let mut task = Task::new(1, "Test".into(), Priority::Low).unwrap();
        let _ = task.complete();
        assert_eq!(task.status(), &Status::Todo);
    }

    #[test]
    fn cannot_complete_a_todo_task() {
        let mut task = Task::new(1, "Test".into(), Priority::Low).unwrap();
        assert_eq!(
            task.complete(),
            Err(TaskError::InvalidTransition {
                task_id: 1,
                from: Status::Todo,
                to: Status::Completed,
            })
        );
    }

    #[test]
    fn blank_title_is_rejected() {
        let result = Task::new(1, "   ".into(), Priority::Low);
        assert_eq!(result.unwrap_err(), TaskError::EmptyTitle);
    }

    #[test]
    fn rename_rejects_blank_title() {
        let mut task = Task::new(1, "Test".into(), Priority::Low).unwrap();
        assert_eq!(task.rename("  ".into()), Err(TaskError::EmptyTitle));
    }

    #[test]
    fn short_title_cuts_ascii() {
        let task = Task::new(1, "Write docs".into(), Priority::Low).unwrap();
        assert_eq!(task.short_title(5), "Write");
    }

    #[test]
    fn short_title_respects_multibyte_chars() {
        let task = Task::new(1, "Café au lait".into(), Priority::Low).unwrap();
        assert_eq!(task.short_title(4), "Café");
    }

    #[test]
    fn short_title_keeps_short_titles_whole() {
        let task = Task::new(1, "Docs".into(), Priority::Low).unwrap();
        assert_eq!(task.short_title(10), "Docs");
    }

    #[test]
    fn longer_title_returns_longer_title() {
        let task1 = Task::new(1, "Short".into(), Priority::Low).unwrap();
        let task2 = Task::new(2, "Longer title".into(), Priority::Low).unwrap();
        assert_eq!(longer_title(&task1, &task2), "Longer title");
    }

    #[test]
    fn task_without_due_date_is_never_overdue() {
        let task = Task::new(1, "Test".into(), Priority::Low).unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        assert!(!task.is_overdue(today));
    }

    #[test]
    fn task_due_yesterday_is_overdue() {
        let mut task = Task::new(1, "Test".into(), Priority::Low).unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        task.set_due(NaiveDate::from_ymd_opt(2026, 12, 9));
        assert!(task.is_overdue(today));
    }

    #[test]
    fn task_due_today_is_not_overdue() {
        let mut task = Task::new(1, "Test".into(), Priority::Low).unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        task.set_due(Some(today));
        assert!(!task.is_overdue(today));
    }

    #[test]
    fn completed_task_is_not_overdue_even_if_due_date_passed() {
        let mut task = Task::new(1, "Test".into(), Priority::Low).unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        task.set_due(NaiveDate::from_ymd_opt(2026, 12, 9));
        task.start().unwrap();
        task.complete().unwrap();
        assert!(!task.is_overdue(today));
    }
}
