use chrono::NaiveDate;
use rusqlite::{Connection, params};
use tracing::{debug, info};

use crate::error::TaskError;
use crate::priority::Priority;
use crate::status::Status;
use crate::task::Task;
use crate::task_list::TaskList;

/// Create the tasks table if it doesn't exist yet.
pub fn init(conn: &Connection) -> Result<(), TaskError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS tasks (
            id             INTEGER PRIMARY KEY,
            title          TEXT NOT NULL,
            priority       TEXT NOT NULL,
            status         TEXT NOT NULL,
            blocked_reason TEXT,
            due            TEXT
        );",
    )?;
    Ok(())
}

/// Open (or create) the database at `path`, and make sure the table exists.
pub fn open(path: &std::path::Path) -> Result<Connection, TaskError> {
    info!(path = %path.display(), "opening database");
    let conn = Connection::open(path)?;
    init(&conn)?;
    Ok(conn)
}

/// Replace everything in the database with the tasks in `list`, in one transaction.
pub fn save_list(conn: &mut Connection, list: &TaskList) -> Result<(), TaskError> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM tasks", [])?;
    {
        let mut stmt = tx.prepare(
            "INSERT INTO tasks (id, title, priority, status, blocked_reason, due)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for task in list.tasks() {
            stmt.execute(params![
                task.id(),
                task.title(),
                task.priority().to_string(),
                task.status().kind(),
                task.status().reason(),
                task.due(),
            ])?;
        }
    }
    tx.commit()?;
    debug!(count = list.tasks().len(), "saved tasks");
    Ok(())
}

/// Load every task from the database.
pub fn load_list(conn: &Connection) -> Result<TaskList, TaskError> {
    let mut stmt = conn.prepare(
        "SELECT id, title, priority, status, blocked_reason, due
         FROM tasks ORDER BY id",
    )?;

    // Stage 1: raw values from each row
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, u32>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, Option<String>>(4)?,
            row.get::<_, Option<NaiveDate>>(5)?,
        ))
    })?;

    // Stage 2: turn each row into a Task, validating as we go
    let mut tasks = Vec::new();
    for row in rows {
        let (id, title, priority, status, reason, due) = row?;
        let priority: Priority = priority.parse()?;
        let status = Status::from_parts(&status, reason)?;
        let task = Task::from_parts(id, title, priority, status, due)?;
        tasks.push(task);
    }

    debug!(count = tasks.len(), "loaded tasks");
    Ok(TaskList::from_tasks(tasks))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init(&conn).unwrap();
        conn
    }

    #[test]
    fn round_trip_preserves_tasks() {
        let mut list = TaskList::new();
        list.add("Plain todo".into(), Priority::Low).unwrap();
        let id2 = list
            .add("In progress, with a due date".into(), Priority::High)
            .unwrap();
        let id3 = list.add("Blocked".into(), Priority::Critical).unwrap();
        list.start_task(id2).unwrap();
        list.set_due(id2, NaiveDate::from_ymd_opt(2026, 12, 15))
            .unwrap();
        list.block_task(id3, "Waiting on API keys".into()).unwrap();

        let mut conn = test_db();
        save_list(&mut conn, &list).unwrap();
        let loaded = load_list(&conn).unwrap();

        assert_eq!(loaded.tasks(), list.tasks());
    }

    #[test]
    fn saving_twice_does_not_duplicate() {
        let mut list = TaskList::new();
        list.add("Task 1".into(), Priority::Low).unwrap();
        list.add("Task 2".into(), Priority::High).unwrap();

        let mut conn = test_db();
        save_list(&mut conn, &list).unwrap();
        save_list(&mut conn, &list).unwrap();

        assert_eq!(load_list(&conn).unwrap().len(), 2);
    }

    #[test]
    fn ids_continue_after_load() {
        let mut list = TaskList::new();
        list.add("Task 1".into(), Priority::Low).unwrap();
        list.add("Task 2".into(), Priority::High).unwrap();
        list.add("Task 3".into(), Priority::Medium).unwrap();

        let mut conn = test_db();
        save_list(&mut conn, &list).unwrap();

        let mut loaded = load_list(&conn).unwrap();
        let new_id = loaded.add("Task 4".into(), Priority::Medium).unwrap();
        assert_eq!(new_id, 4);
    }

    #[test]
    fn corrupt_status_is_reported() {
        let conn = test_db();
        conn.execute(
            "INSERT INTO tasks (id, title, priority, status) VALUES (1, 'X', 'High', 'banana')",
            [],
        )
        .unwrap();

        assert!(matches!(load_list(&conn), Err(TaskError::CorruptData(_))));
    }
}
