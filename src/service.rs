use chrono::NaiveDate;
use tracing::{debug, warn};

use crate::error::TaskError;
use crate::priority::Priority;
use crate::storage::Storage;
use crate::task_list::TaskList;

/// Task operations that load from and save to any storage.
pub struct TaskService<S> {
    storage: S,
}

impl<S: Storage> TaskService<S> {
    pub fn new(storage: S) -> Self {
        TaskService { storage }
    }

    /// The current tasks, for reading.
    pub fn tasks(&self) -> Result<TaskList, TaskError> {
        self.storage.load()
    }

    pub fn add(
        &mut self,
        title: String,
        priority: Priority,
        due: Option<NaiveDate>,
    ) -> Result<u32, TaskError> {
        self.update(|list| {
            let id = list.add(title, priority)?;
            if due.is_some() {
                list.set_due(id, due)?;
            }
            Ok(id)
        })
    }

    pub fn start(&mut self, id: u32) -> Result<(), TaskError> {
        self.update(|list| list.start_task(id))
    }

    pub fn complete(&mut self, id: u32) -> Result<(), TaskError> {
        self.update(|list| list.complete_task(id))
    }

    pub fn block(&mut self, id: u32, reason: String) -> Result<(), TaskError> {
        self.update(|list| list.block_task(id, reason))
    }

    /// Replace all stored tasks with `imported`. Returns how many tasks there are now.
    pub fn import(&mut self, imported: TaskList) -> Result<usize, TaskError> {
        self.update(|list| {
            warn!(replaced = list.len(), "import replaces all existing tasks");
            *list = imported;
            Ok(list.len())
        })
    }

    /// Load the list, apply `change`, and save only if `change` succeeded.
    fn update<T>(
        &mut self,
        change: impl FnOnce(&mut TaskList) -> Result<T, TaskError>,
    ) -> Result<T, TaskError> {
        let mut list = self.storage.load()?;
        let result = match change(&mut list) {
            Ok(result) => result,
            Err(e) => {
                debug!(error = %e, "change rejected; nothing saved");
                return Err(e);
            }
        };
        self.storage.save(&list)?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::Status;
    use crate::storage::MemoryStorage;

    /// A storage that counts how many times `save` is called.
    #[derive(Default)]
    struct CountingStorage {
        inner: MemoryStorage,
        saves: usize,
    }

    impl Storage for CountingStorage {
        fn load(&self) -> Result<TaskList, TaskError> {
            self.inner.load()
        }

        fn save(&mut self, list: &TaskList) -> Result<(), TaskError> {
            self.saves += 1;
            self.inner.save(list)
        }
    }

    fn service() -> TaskService<CountingStorage> {
        TaskService::new(CountingStorage::default())
    }

    #[test]
    fn add_saves_the_new_task() {
        let mut service = service();
        let id = service
            .add("Write docs".into(), Priority::Low, None)
            .unwrap();
        assert_eq!(id, 1);
        assert_eq!(service.tasks().unwrap().len(), 1);
    }

    #[test]
    fn successful_change_saves_once() {
        let mut service = service();
        let id = service
            .add("Write docs".into(), Priority::Low, None)
            .unwrap();
        service.start(id).unwrap();
        assert_eq!(service.storage.saves, 2);
    }

    #[test]
    fn failed_change_does_not_save() {
        let mut service = service();
        service
            .add("Write docs".into(), Priority::Low, None)
            .unwrap();

        assert!(service.start(99).is_err());
        assert_eq!(service.storage.saves, 1);
    }

    #[test]
    fn illegal_transition_does_not_save() {
        let mut service = service();
        let id = service
            .add("Write docs".into(), Priority::Low, None)
            .unwrap();

        assert!(service.complete(id).is_err());
        assert_eq!(service.storage.saves, 1);

        let list = service.tasks().unwrap();
        assert_eq!(list.get(id).unwrap().status(), &Status::Todo);
    }
}
