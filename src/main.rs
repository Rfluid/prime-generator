mod cmd;
mod prime;
mod random;

use clap::{Parser, Subcommand};
use log::LevelFilter;

#[derive(Parser)]
#[command(
    name = "prime-generator",
    version,
    author = "Ruy Vieira",
    about = "A CLI for generating pseudo-random numbers and testing primality.",
    long_about = "This tool implements and analyzes algorithms for pseudo-random number generation and primality testing, focusing on cryptographic applications. It allows generating numbers of different bit sizes and verifying the primality of arbitrary inputs."
)]
struct Cli {
    /// Enables verbose mode for detailed execution logs.
    /// Can be used multiple times to increase verbosity (e.g., -v, -v -v).
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    verbose: u8,

    /// Sets a maximum execution time in seconds for the command.
    #[arg(short, long, global = true, value_name = "SECONDS")]
    timeout_secs: Option<u64>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generates pseudo-random or prime numbers using one of the implemented algorithms.
    Generate {
        #[command(subcommand)]
        action: cmd::generate::GenerateAction,
    },
    /// Checks whether one or more numbers are probably prime.
    Verify {
        #[command(subcommand)]
        action: cmd::verify::VerifyAction,
    },
}

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    let cli = Cli::parse();

    env_logger::Builder::new()
        .filter_level(match cli.verbose {
            0 => LevelFilter::Warn,
            1 => LevelFilter::Info,
            2 => LevelFilter::Debug,
            _ => LevelFilter::Trace,
        })
        .init();

    if cli.verbose > 0 {
        log::info!("Verbose mode enabled: level {}", cli.verbose);
    }

    if let Some(timeout) = cli.timeout_secs {
        log::debug!("Timeout set to: {} seconds", timeout);
    }

    match cli.command {
        Commands::Generate { action } => {
            // Pass the global values to your handlers!
            cmd::generate::handle_generate_command(action, cli.verbose, cli.timeout_secs).await?;
        }
        Commands::Verify { action } => {
            cmd::verify::handle_verify_command(action, cli.verbose, cli.timeout_secs).await?;
        }
    }

    Ok(())
}
