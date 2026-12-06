use clap::{Parser, Subcommand};
use devtask::error::TaskError;
use devtask::priority::Priority;
use devtask::task_list::TaskList;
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
    },
    /// List tasks, highest priority first
    List,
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

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), TaskError> {
    let mut list = demo_list()?;

    match cli.command {
        Command::Add { title, priority } => {
            let id = list.add(title, priority)?;
            println!("Added task #{id}");
        }
        Command::List => {
            for task in list.sorted_by_priority() {
                println!("{task}");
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
    Ok(list)
}