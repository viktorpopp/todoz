use anyhow::{Result, anyhow};
use clap::{Args, Parser, Subcommand};
use libtodoz::Connection;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new iton to your todo-list
    Add(AddArgs),
    /// List tasks
    List,
    /// Check task bu index
    Check(IndexArgs),
    /// Remove task by index
    Rm(IndexArgs),
}

#[derive(Args)]
struct AddArgs {
    #[arg(num_args = 1.., required = true)]
    chunks: Vec<String>,
}

#[derive(Args)]
struct IndexArgs {
    index: i32,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let conn = Connection::open().map_err(|e| anyhow!("{}", e))?;
    conn.create_list("__cli_list")?;

    let lists = conn.get_lists()?;

    // find the list named "__cli_list"
    let our_list = lists
        .into_iter()
        .find(|l| l.1 == "__cli_list")
        .ok_or(anyhow!("list \"__cli_list\" not found"))?;

    match cli.command {
        Commands::Add(AddArgs { chunks }) => {
            let task = chunks.join(" ");
            conn.add_task(task.as_str(), our_list.0)?;
        }
        Commands::List => {
            let tasks = conn.get_tasks()?;
            for t in tasks {
                println!("{} [{}] {}", t.0, if t.2 { "X" } else { " " }, t.1)
            }
        }
        Commands::Check(IndexArgs { index }) => conn.toggle_task(index)?,
        Commands::Rm(IndexArgs { index }) => conn.remove_task(index, our_list.0)?,
    }

    Ok(())
}
