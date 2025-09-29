pub mod prime;

use anyhow::Result;
use clap::{Subcommand, ValueEnum};

/// Selects the primality testing algorithm.
/// Deriving ValueEnum allows clap to use it directly as a CLI argument.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum PrimalityAlgorithm {
    /// Miller-Rabin primality test
    MillerRabin,
    /// Fermat primality test
    Fermat,
}

/// Actions available for the `verify` command.
#[derive(Subcommand)]
pub enum VerifyAction {
    /// Checks if one or more numbers are likely prime using a specific algorithm.
    Prime {
        /// The number of rounds used to verify primality.
        #[arg(short, long, default_value_t = 20)]
        rounds: usize,

        /// The primality test algorithm to use.
        #[arg(short, long)]
        algorithm: PrimalityAlgorithm,

        /// The list of numbers to check.
        #[arg(required = true, num_args = 1..)]
        numbers: Vec<String>,
    },
}

/// Entry point for all `verify` commands.
/// Delegates the action to the appropriate module.
pub async fn handle_verify_command(
    action: VerifyAction,
    verbose: u8,
    timeout_secs: Option<u64>,
) -> Result<()> {
    // Debug log, using the global `verbose` flag
    if verbose > 0 {
        log::info!("Initializing verify command...");
    }

    match action {
        VerifyAction::Prime {
            algorithm,
            numbers,
            rounds,
        } => {
            prime::handle_prime_verification(algorithm, numbers, rounds, verbose, timeout_secs)
                .await?;
        }
    }

    Ok(())
}
