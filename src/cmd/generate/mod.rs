pub mod prime;
pub mod random;

use crate::cmd::verify::PrimalityAlgorithm;
use anyhow::Result;
use clap::{Subcommand, ValueEnum};

/// Selects the pseudorandom number generation algorithm.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum RandomAlgorithm {
    /// Xorshift algorithm, known for its speed and simplicity.
    Xorshift,
    /// Linear Congruential Generator (LCG), a classic and widely known algorithm.
    Lcg,
}

/// Actions available for the `generate` command.
#[derive(Subcommand)]
pub enum GenerateAction {
    /// Generates one or more pseudorandom numbers of a specified bit size.
    Random {
        /// The random generation algorithm to use.
        #[arg(short, long)]
        algorithm: RandomAlgorithm,

        /// The desired bit size of the generated number(s).
        #[arg(short, long)]
        bit_size: u32,

        /// The quantity of numbers to generate.
        #[arg(short, long, default_value_t = 1)]
        quantity: u32,
    },

    /// Generates one or more prime numbers of a specified bit size.
    /// This involves generating random candidates and then testing them for primality.
    Prime {
        /// The number of rounds used to verify primality.
        #[arg(short, long, default_value_t = 20)]
        rounds: usize,

        /// The random algorithm for generating number candidates.
        #[arg(long, help_heading = "Algorithms")]
        random_algorithm: RandomAlgorithm,

        /// The primality test for verifying the candidates.
        #[arg(long, help_heading = "Algorithms")]
        primality_algorithm: PrimalityAlgorithm,

        /// The desired bit size of the generated prime(s).
        #[arg(short, long)]
        bit_size: u32,

        /// The quantity of primes to generate.
        #[arg(short, long, default_value_t = 1)]
        quantity: u32,
    },
}

/// Entry point for all `generate` commands.
/// Delegates the action to the appropriate submodule handler.
pub async fn handle_generate_command(
    action: GenerateAction,
    verbose: u8,
    timeout_secs: Option<u64>,
) -> Result<()> {
    if verbose > 1 {
        // Corresponds to INFO level with your new setup
        log::info!("Initializing generate command...");
    }

    match action {
        GenerateAction::Random {
            algorithm,
            bit_size,
            quantity,
        } => {
            random::handle_random_generation(algorithm, bit_size, quantity, verbose, timeout_secs)
                .await?;
        }
        GenerateAction::Prime {
            random_algorithm,
            primality_algorithm,
            bit_size,
            quantity,
            rounds,
        } => {
            prime::handle_prime_generation(
                random_algorithm,
                primality_algorithm,
                bit_size,
                quantity,
                rounds,
                verbose,
                timeout_secs,
            )
            .await?;
        }
    }

    Ok(())
}
