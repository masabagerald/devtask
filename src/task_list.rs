use chrono::NaiveDate;

use crate::error::TaskError;
use crate::priority::Priority;
use crate::status::Status;
use crate::task::Task;

#[derive(Debug, Clone)]
pub struct TaskList {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TaskList {
    pub fn new() -> Self {
        TaskList {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, title: String, priority: Priority) -> Result<u32, TaskError> {
        let task = Task::new(self.next_id, title, priority)?;
        let id = task.id();
        self.tasks.push(task);
        self.next_id += 1;
        Ok(id)
    }

    pub fn get(&self, id: u32) -> Option<&Task> {
        self.tasks.iter().find(|task| task.id() == id)
    }

    pub fn len(&self) -> usize {
        self.tasks.len()
    }
    fn get_mut(&mut self, id: u32) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|task| task.id() == id)
    }

    pub fn start_task(&mut self, id: u32) -> Result<(), TaskError> {
        let task = self.get_mut(id).ok_or(TaskError::TaskNotFound(id))?;
        task.start()
    }

    pub fn complete_task(&mut self, id: u32) -> Result<(), TaskError> {
        let task = self.get_mut(id).ok_or(TaskError::TaskNotFound(id))?;
        task.complete()
    }

    pub fn block_task(&mut self, id: u32, reason: String) -> Result<(), TaskError> {
        let task = self.get_mut(id).ok_or(TaskError::TaskNotFound(id))?;
        task.block(reason)
    }

    pub fn by_status(&self, status: &Status) -> Vec<&Task> {
        self.tasks
            .iter()
            .filter(|task| task.status().same_kind(status))
            .collect()
    }

    pub fn titles(&self) -> Vec<&str> {
        self.tasks.iter().map(|task| task.title()).collect()
    }

    pub fn count_by_status(&self, status: &Status) -> usize {
        self.tasks
            .iter()
            .filter(|task| task.status().same_kind(status))
            .count()
    }

    pub fn sorted_by_priority(&self) -> Vec<&Task> {
        let mut tasks: Vec<&Task> = self.tasks.iter().collect();
        tasks.sort_by(|a, b| b.priority().cmp(&a.priority()));
        tasks
    }

    pub fn search(&self, query: &str) -> Vec<&Task> {
        let query = query.to_lowercase();
        self.tasks
            .iter()
            .filter(|task| task.title().to_lowercase().contains(&query))
            .collect()
    }

    pub fn set_due(&mut self, id: u32, due: Option<NaiveDate>) -> Result<(), TaskError> {
        let task = self.get_mut(id).ok_or(TaskError::TaskNotFound(id))?;
        task.set_due(due);
        Ok(())
    }

    pub fn overdue(&self, today: NaiveDate) -> Vec<&Task> {
        self.tasks
            .iter()
            .filter(|task| task.is_overdue(today))
            .collect()
    }
    /// Rebuild a list from stored tasks. The next id continues after the highest one.
    pub(crate) fn from_tasks(tasks: Vec<Task>) -> Self {
        // next_id = highest id + 1, or 1 if there are no tasks
        let next_id = tasks.iter().map(|task| task.id()).max().unwrap_or(0) + 1;
        TaskList { tasks, next_id }
    }

    /// All tasks, in the order they were added.
    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }
}

impl Default for TaskList {
    fn default() -> Self {
        Self::new()
    }
}
pub fn parse_id(input: &str) -> Result<u32, TaskError> {
    let id = input.trim().parse::<u32>()?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::Status;

    #[test]
    fn ids_are_assigned_in_order() {
        let mut list = TaskList::new();
        let first = list.add("First".into(), Priority::Low).unwrap();
        let second = list.add("Second".into(), Priority::Low).unwrap();
        assert_eq!(first, 1);
        assert_eq!(second, 2);
    }

    #[test]
    fn get_missing_id_returns_none() {
        // create a list, add one task, then check that list.get(99) is None
    }

    #[test]
    fn blank_title_does_not_use_an_id() {
        // 1. add a blank title "   " and check that it is an error
        // 2. add a valid title and check that its id is 1
    }

    #[test]
    fn starting_missing_task_fails() {
        let mut list = TaskList::new();
        assert_eq!(list.start_task(99), Err(TaskError::TaskNotFound(99)));
    }

    #[test]
    fn start_task_changes_status() {
        let mut list = TaskList::new();
        let id = list.add("Test".into(), Priority::Low).unwrap();
        list.start_task(id).unwrap();

        let task = list.get(id).unwrap();
        assert_eq!(task.status(), &Status::InProgress);
    }

    #[test]
    fn by_status_returns_only_matching() {
        let mut list = crate::task_list::TaskList::new();
        let id1 = list.add("Task 1".into(), Priority::Low).unwrap();
        list.add("Task 2".into(), Priority::Medium).unwrap();
        let _ = list.start_task(id1);
        let completed_tasks = list.by_status(&Status::Completed);
        assert!(completed_tasks.is_empty());
    }

    #[test]
    fn sorted_by_priority_puts_critical_first() {
        let mut list = crate::task_list::TaskList::new();
        let _ = list.add("Low".into(), Priority::Low);
        let _ = list.add("Critical".into(), Priority::Critical);
        let _ = list.add("Medium".into(), Priority::Medium);
        let sorted = list.sorted_by_priority();
        assert_eq!(sorted[0].priority(), &Priority::Critical);
    }

    #[test]
    fn titles_lists_all_titles() {
        let mut list = crate::task_list::TaskList::new();
        let _ = list.add("Task 1".into(), Priority::Low);
        let _ = list.add("Task 2".into(), Priority::Medium);
        let titles = list.titles();
        assert_eq!(titles, vec!["Task 1", "Task 2"]);
    }

    #[test]
    fn by_status_finds_blocked_regardless_of_reason() {
        let mut list = TaskList::new();
        let id = list.add("A".into(), Priority::Low).unwrap();
        list.block_task(id, "Waiting on API keys".into()).unwrap();

        let found = list.by_status(&Status::Blocked {
            blocked_reason: "anything".into(),
        });
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn search_is_case_insensitive() {
        let mut list = TaskList::new();
        let _ = list.add("Write docs".into(), Priority::Low);

        let results = list.search("DOCS");
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn search_with_no_matches_returns_empty() {
        let mut list = TaskList::new();
        let _ = list.add("Write docs".into(), Priority::Low);

        let results = list.search("nonexistent");
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn search_accepts_a_string_too() {
        let mut list = TaskList::new();
        let _ = list.add("Write docs".into(), Priority::Low);

        let query = String::from("docs");
        let results = list.search(&query);
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn parse_id_accepts_a_number() {
        assert_eq!(parse_id(" 42 "), Ok(42));
    }

    #[test]
    fn parse_id_rejects_text() {
        assert!(matches!(parse_id("abc"), Err(TaskError::InvalidNumber(_))));
    }

    #[test]
    fn parse_id_rejects_negative() {
        assert!(parse_id("-1").is_err());
    }

    #[test]
    fn from_tasks_continues_ids() {
        let tasks = vec![
            Task::new(1, "A".into(), Priority::Low).unwrap(),
            Task::new(5, "B".into(), Priority::Low).unwrap(),
        ];
        let mut list = TaskList::from_tasks(tasks);
        let id = list.add("C".into(), Priority::Low).unwrap();
        assert_eq!(id, 6);
    }
}
