use crate::cmd::verify::PrimalityAlgorithm;
use crate::prime::{fermat, miller_rabin};
use anyhow::{Context, Result};
use log::{debug, info};
use num_bigint::BigUint;
use std::str::FromStr;
use std::time::Instant;

/// Orchestrates the primality check for a list of numbers.
pub async fn handle_prime_verification(
    algorithm: PrimalityAlgorithm,
    numbers: Vec<String>,
    rounds: usize,
    _verbose: u8,
    _timeout_secs: Option<u64>,
) -> Result<()> {
    // Info level: general progress message, always visible
    info!("Verifying primality with algorithm: {:?}", algorithm);

    for num_str in numbers {
        let start_time = Instant::now();

        let number = BigUint::from_str(&num_str)
            .with_context(|| format!("Failed to parse '{}' as a positive integer.", num_str))?;

        info!("Checking number: {}", number);

        let is_prime = match algorithm {
            PrimalityAlgorithm::MillerRabin => miller_rabin::is_probably_prime(&number, rounds),
            PrimalityAlgorithm::Fermat => fermat::is_probably_prime(&number, rounds),
        };

        let result_text = if is_prime {
            "is probably prime"
        } else {
            "is composite"
        };

        let duration = start_time.elapsed();
        // Info level: the final result of an operation, always visible
        println!("{} {}", number, result_text);
        // Debug level: the timing results are visible with -vv
        debug!("Number {} check took {:.2?}", number, duration);
    }

    Ok(())
}
