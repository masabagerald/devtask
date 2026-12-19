mod config;

use chrono::{Local, NaiveDate};
use clap::{Parser, Subcommand, ValueEnum};
use config::Config;
use devtask::priority::Priority;
use devtask::record;
use devtask::service::TaskService;
use devtask::status::Status;
use devtask::storage::{MemoryStorage, SqliteStorage, Storage};
use std::cmp::Reverse;
use std::error::Error;
use std::path::PathBuf;
use std::{env, fs, process};
use tracing::{Level, info};

/// A simple task manager
#[derive(Parser)]
#[command(name = "devtask", version, about)]
struct Cli {
    /// Show what a command would do, without saving anything
    #[arg(long, global = true)]
    dry_run: bool,

    /// Show more detail: -v for info, -vv for debug
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    verbose: u8,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Add a new task
    Add {
        /// Title of the task
        title: String,
        /// Priority: low, medium, high or critical [default: from config, or medium]
        #[arg(short, long)]
        priority: Option<Priority>,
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
    /// Export all tasks to a file
    Export {
        /// File to write
        path: PathBuf,
        /// File format
        #[arg(long, value_enum, default_value = "json")]
        format: ExportFormat,
    },
    /// Replace all tasks with the ones in a JSON file
    Import {
        /// File to read
        path: PathBuf,
    },
    /// Show where the config file is, and the settings in effect
    Config,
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

/// File formats for `export`.
#[derive(Clone, Copy, ValueEnum)]
enum ExportFormat {
    Json,
    Csv,
}

/// Where the database lives: $DEVTASK_DB, then the config file, then the standard data folder.
fn db_path(config: &Config) -> Result<PathBuf, Box<dyn Error>> {
    if let Ok(path) = env::var("DEVTASK_DB") {
        return Ok(PathBuf::from(path));
    }
    if let Some(path) = &config.database {
        return Ok(path.clone());
    }
    let dir = dirs::data_dir()
        .ok_or("could not find a data directory")?
        .join("devtask");
    fs::create_dir_all(&dir)?;
    Ok(dir.join("tasks.db"))
}

/// The real database, or an in-memory copy of it for --dry-run.
fn choose_storage(dry_run: bool, config: &Config) -> Result<Box<dyn Storage>, Box<dyn Error>> {
    let sqlite = SqliteStorage::open(&db_path(config)?)?;
    if dry_run {
        info!("dry run: changes go to an in-memory copy");
        let copy = MemoryStorage::from(sqlite.load()?);
        Ok(Box::new(copy))
    } else {
        Ok(Box::new(sqlite))
    }
}

/// Send log messages to stderr. -v shows info, -vv shows debug.
fn init_logging(verbose: u8) {
    let level = match verbose {
        0 => Level::WARN,
        1 => Level::INFO,
        _ => Level::DEBUG,
    };
    tracing_subscriber::fmt()
        .with_max_level(level)
        .with_writer(std::io::stderr)
        .without_time()
        .with_target(false)
        .init();
}

fn main() {
    let cli = Cli::parse();
    init_logging(cli.verbose);
    if let Err(e) = run(cli) {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    let config = config::load()?;
    let today = Local::now().date_naive();
    let dry_run = cli.dry_run;
    let mut service = TaskService::new(choose_storage(dry_run, &config)?);

    match cli.command {
        Command::Add {
            title,
            priority,
            due,
        } => {
            let priority = priority.unwrap_or(config.default_priority);
            let id = service.add(title, priority, due)?;
            println!("Added task #{id}");
        }
        Command::List { status, overdue } => {
            let list = service.tasks()?;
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
            service.start(id)?;
            println!("Started task #{id}");
        }
        Command::Complete { id } => {
            service.complete(id)?;
            println!("Completed task #{id}");
        }
        Command::Block { id, reason } => {
            service.block(id, reason)?;
            println!("Blocked task #{id}");
        }
        Command::Search { query } => {
            let list = service.tasks()?;
            let results = list.search(&query);
            if results.is_empty() {
                println!("No tasks found matching '{query}'");
            } else {
                for task in results {
                    println!("{task}");
                }
            }
        }
        Command::Export { path, format } => {
            let list = service.tasks()?;
            let text = match format {
                ExportFormat::Json => record::to_json(&list)? + "\n",
                ExportFormat::Csv => record::to_csv(&list)?,
            };
            fs::write(&path, text)
                .map_err(|e| format!("could not write {}: {e}", path.display()))?;
            println!("Exported {} tasks to {}", list.len(), path.display());
        }
        Command::Import { path } => {
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("could not read {}: {e}", path.display()))?;
            let list = record::from_json(&text)?;
            let count = service.import(list)?;
            println!("Imported {count} tasks from {}", path.display());
        }
        Command::Config => {
            match config::config_path() {
                Some(path) => println!("Config file:      {}", path.display()),
                None => println!("Config file:      (no config folder on this system)"),
            }
            println!("Database:         {}", db_path(&config)?.display());
            println!("Default priority: {}", config.default_priority);
        }
    }

    if dry_run {
        println!("(dry run: nothing was saved)");
    }

    Ok(())
}
