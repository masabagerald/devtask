use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

/// A `devtask` command that uses a database and config file inside `dir`.
fn devtask(dir: &TempDir) -> Command {
    let mut cmd = Command::cargo_bin("devtask").unwrap();
    cmd.env("DEVTASK_DB", dir.path().join("tasks.db"));
    cmd.env("DEVTASK_CONFIG", dir.path().join("config.toml"));
    cmd
}

#[test]
fn added_task_is_still_there_in_the_next_run() {
    let dir = TempDir::new().unwrap();

    devtask(&dir)
        .args(["add", "Write docs"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Added task #1"));

    devtask(&dir)
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("Write docs"));
}

#[test]
fn unknown_task_fails_with_exit_code_1() {
    let dir = TempDir::new().unwrap();

    devtask(&dir)
        .args(["start", "99"])
        .assert()
        .failure()
        .code(1)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("Task #99 not found"));
}

#[test]
fn invalid_priority_is_a_usage_error() {
    let dir = TempDir::new().unwrap();

    devtask(&dir)
        .args(["add", "X", "--priority", "urgent"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("urgent"));
}

#[test]
fn dry_run_does_not_save() {
    let dir = TempDir::new().unwrap();

    devtask(&dir)
        .args(["--dry-run", "add", "Dry run task"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Added task #1"))
        .stdout(predicate::str::contains("dry run: nothing was saved"));

    devtask(&dir)
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("Dry run task").not());
}

#[test]
fn config_default_priority_is_used() {
    let dir = TempDir::new().unwrap();
    std::fs::write(dir.path().join("config.toml"), "default_priority = \"high\"\n").unwrap();

    devtask(&dir).args(["add", "Uses config"]).assert().success();

    devtask(&dir)
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("Priority: High"));
}

#[test]
fn export_then_import_round_trip() {
    let source = TempDir::new().unwrap();
    let export_file = source.path().join("tasks.json");

    devtask(&source).args(["add", "First task"]).assert().success();
    devtask(&source).args(["add", "Second task"]).assert().success();
    devtask(&source)
        .arg("export")
        .arg(&export_file)
        .assert()
        .success();

    let target = TempDir::new().unwrap();
    devtask(&target)
        .arg("import")
        .arg(&export_file)
        .assert()
        .success()
        .stdout(predicate::str::contains("Imported 2 tasks"));

    devtask(&target)
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("First task"))
        .stdout(predicate::str::contains("Second task"));
}

#[test]
fn invalid_config_is_reported() {
    let dir = TempDir::new().unwrap();
    std::fs::write(dir.path().join("config.toml"), "default_priorty = \"high\"\n").unwrap();

    devtask(&dir)
        .arg("list")
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("default_priorty"));
}