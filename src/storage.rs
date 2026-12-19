use std::path::Path;

use rusqlite::Connection;

use crate::db;
use crate::error::TaskError;
use crate::task_list::TaskList;

/// Somewhere tasks can be loaded from and saved to.
pub trait Storage {
    fn load(&self) -> Result<TaskList, TaskError>;
    fn save(&mut self, list: &TaskList) -> Result<(), TaskError>;
}

/// Lets a boxed storage, including `Box<dyn Storage>`, be used wherever a `Storage` is expected.
impl<S: Storage + ?Sized> Storage for Box<S> {
    fn load(&self) -> Result<TaskList, TaskError> {
        (**self).load()
    }

    fn save(&mut self, list: &TaskList) -> Result<(), TaskError> {
        (**self).save(list)
    }
}

/// Stores tasks in an SQLite database.
pub struct SqliteStorage {
    conn: Connection,
}

impl SqliteStorage {
    pub fn open(path: &Path) -> Result<Self, TaskError> {
        Ok(SqliteStorage {
            conn: db::open(path)?,
        })
    }
}

impl Storage for SqliteStorage {
    fn load(&self) -> Result<TaskList, TaskError> {
        db::load_list(&self.conn)
    }

    fn save(&mut self, list: &TaskList) -> Result<(), TaskError> {
        db::save_list(&mut self.conn, list)
    }
}

/// Keeps tasks in memory. Nothing is written to disk.
/// Used for tests and for `--dry-run`.
#[derive(Default)]
pub struct MemoryStorage {
    list: TaskList,
}

impl From<TaskList> for MemoryStorage {
    fn from(list: TaskList) -> Self {
        MemoryStorage { list }
    }
}

impl Storage for MemoryStorage {
    fn load(&self) -> Result<TaskList, TaskError> {
        Ok(self.list.clone())
    }

    fn save(&mut self, list: &TaskList) -> Result<(), TaskError> {
        self.list = list.clone();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::priority::Priority;

    fn sample_list() -> TaskList {
        let mut list = TaskList::new();
        list.add("First".into(), Priority::High).unwrap();
        let id = list.add("Second".into(), Priority::Low).unwrap();
        list.block_task(id, "Waiting on API keys".into()).unwrap();
        list
    }

    /// The same check works for every Storage implementation.
    fn check_round_trip(storage: &mut impl Storage) {
        let list = sample_list();
        storage.save(&list).unwrap();
        let loaded = storage.load().unwrap();
        assert_eq!(loaded.tasks(), list.tasks());
    }

    #[test]
    fn memory_storage_starts_empty() {
        let storage = MemoryStorage::default();
        assert_eq!(storage.load().unwrap().len(), 0);
    }

    #[test]
    fn memory_storage_round_trip() {
        check_round_trip(&mut MemoryStorage::default());
    }

    #[test]
    fn sqlite_storage_round_trip() {
        let mut storage = SqliteStorage::open(Path::new(":memory:")).unwrap();
        check_round_trip(&mut storage);
    }

    #[test]
    fn boxed_storage_round_trip() {
        let mut storage: Box<dyn Storage> = Box::new(MemoryStorage::default());
        check_round_trip(&mut storage);
    }

    #[test]
    fn memory_storage_from_list_keeps_tasks() {
        let list = sample_list();
        let storage = MemoryStorage::from(list.clone());
        assert_eq!(storage.load().unwrap().tasks(), list.tasks());
    }

    #[test]
    fn changes_after_save_are_not_stored() {
        let mut storage = MemoryStorage::default();
        let mut list = sample_list();
        storage.save(&list).unwrap();

        list.add("Not saved".into(), Priority::Medium).unwrap();

        assert_eq!(storage.load().unwrap().len(), 2);
    }
}
