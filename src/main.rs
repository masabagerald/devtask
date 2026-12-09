use chrono::{Local, NaiveDate};
use clap::{Parser, Subcommand, ValueEnum};
use devtask::error::TaskError;
use devtask::priority::Priority;
use devtask::status::Status;
use devtask::task_list::TaskList;
use std::cmp::Reverse;
use std::process;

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

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), TaskError> {
    let today = Local::now().date_naive();
    let mut list = demo_list()?;

    match cli.command {
        Command::Add {
            title,
            priority,
            due,
        } => {
            let id = list.add(title, priority)?;
            if due.is_some() {
                list.set_due(id, due)?;
            }
            println!("Added task #{id}");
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
        }
        Command::Start { id } => {
            list.start_task(id)?;
            println!("Started task #{id}");
        }
        Command::Complete { id } => {
            list.complete_task(id)?;
            println!("Completed task #{id}");
        }
        Command::Block { id, reason } => {
            list.block_task(id, reason)?;
            println!("Blocked task #{id}");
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
        }
    }

    Ok(())
}

fn demo_list() -> Result<TaskList, TaskError> {
    let mut list = TaskList::new();
    list.add("Learn Rust".into(), Priority::High)?;
    list.add("Build a Rust project".into(), Priority::Critical)?;
    list.add("Write docs".into(), Priority::Medium)?;
    list.start_task(1)?;
    list.block_task(3, "Waiting on API keys".into())?;
    list.set_due(2, NaiveDate::from_ymd_opt(2026, 12, 1))?; // in the past: overdue
    list.set_due(3, NaiveDate::from_ymd_opt(2027, 1, 15))?; // in the future
    Ok(list)
}
