use clap::{Parser, Subcommand};
use dotenvy::dotenv;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Bring the search index in line with the notes folder
    Reindex,
    /// Search the notes
    Search { query: String },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();

    let cli = Cli::parse();
    let database_url = std::env::var("DATABASE_URL")?;
    let notes_dir = std::env::var("DATABASE_URL")?;
    let pool = sqlx::PgPool::connect(&database_url).await?;

    match cli.command {
        Command::Reindex => {
            println!("connected!");
        }
        Command::Search { query } => {
            // TODO 5
        }
    }
    Ok(())
}