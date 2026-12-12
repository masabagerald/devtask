use chrono::{Local, NaiveDate};
use clap::{Parser, Subcommand, ValueEnum};
use devtask::db;
use devtask::priority::Priority;
use devtask::status::Status;
use std::cmp::Reverse;
use std::error::Error;
use std::path::PathBuf;
use std::{env, fs, process};

/// A simple task manager
#[derive(Parser)]
#[command(name = "devtask", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Add a new task
    Add {
        /// Title of the task
        title: String,
        /// Priority: low, medium, high or critical
        #[arg(short, long, default_value = "medium")]
        priority: Priority,
        /// Due date, as YYYY-MM-DD
        #[arg(long)]
        due: Option<NaiveDate>,
    },
    /// List tasks, highest priority first
    List {
        /// Only show tasks with this status
        #[arg(short, long)]
        status: Option<StatusFilter>,
        /// Only show tasks past their due date
        #[arg(long)]
        overdue: bool,
    },
    /// Start a task
    Start {
        /// ID of the task
        id: u32,
    },
    /// Mark a task as completed
    Complete {
        /// ID of the task
        id: u32,
    },
    /// Block a task, with a reason
    Block {
        /// ID of the task
        id: u32,
        /// Why the task is blocked
        reason: String,
    },
    /// Search tasks by title
    Search {
        /// Text to look for (case-insensitive)
        query: String,
    },
}

/// The statuses a user can filter by on the command line.
/// Keep in sync with `Status` in the library.
#[derive(Clone, Copy, ValueEnum)]
enum StatusFilter {
    Todo,
    InProgress,
    Completed,
    Blocked,
}

impl StatusFilter {
    fn to_status(self) -> Status {
        match self {
            StatusFilter::Todo => Status::Todo,
            StatusFilter::InProgress => Status::InProgress,
            StatusFilter::Completed => Status::Completed,
            StatusFilter::Blocked => Status::Blocked {
                blocked_reason: String::new(),
            },
        }
    }
}

/// Where the database lives: $DEVTASK_DB if set, otherwise the standard data folder.
fn db_path() -> Result<PathBuf, Box<dyn Error>> {
    if let Ok(path) = env::var("DEVTASK_DB") {
        return Ok(PathBuf::from(path));
    }
    let dir = dirs::data_dir()
        .ok_or("could not find a data directory")?
        .join("devtask");
    fs::create_dir_all(&dir)?;
    Ok(dir.join("tasks.db"))
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    let today = Local::now().date_naive();
    let mut conn = db::open(&db_path()?)?;
    let mut list = db::load_list(&conn)?;

    let changed = match cli.command {
        Command::Add { title, priority, due } => {
            let id = list.add(title, priority)?;
            if due.is_some() {
                list.set_due(id, due)?;
            }
            println!("Added task #{id}");
            true
        }
        Command::List { status, overdue } => {
            let tasks = match status {
                Some(filter) => {
                    let mut tasks = list.by_status(&filter.to_status());
                    tasks.sort_by_key(|t| Reverse(t.priority()));
                    tasks
                }
                None => list.sorted_by_priority(),
            };
            for task in tasks {
                if !overdue || task.is_overdue(today) {
                    println!("{task}");
                }
            }
            false
        }
        Command::Start { id } => {
            list.start_task(id)?;
            println!("Started task #{id}");
            true
        }
        Command::Complete { id } => {
            list.complete_task(id)?;
            println!("Completed task #{id}");
            true
        }
        Command::Block { id, reason } => {
            list.block_task(id, reason)?;
            println!("Blocked task #{id}");
            true
        }
        Command::Search { query } => {
            let results = list.search(&query);
            if results.is_empty() {
                println!("No tasks found matching '{query}'");
            } else {
                for task in results {
                    println!("{task}");
                }
            }
            false
        }
    };

    if changed {
        db::save_list(&mut conn, &list)?;
    }

    Ok(())
}