use crate::cmd::generate::RandomAlgorithm;
use crate::cmd::verify::PrimalityAlgorithm;
use crate::prime::{fermat, miller_rabin};
use crate::random::{lcg, xorshift}; // You will need to create this module
use anyhow::Result;
use log::{debug, info, trace};
use std::time::Instant;

/// Handles the logic for generating a specified quantity of prime numbers.
pub async fn handle_prime_generation(
    random_algorithm: RandomAlgorithm,
    primality_algorithm: PrimalityAlgorithm,
    bit_size: u32,
    quantity: u32,
    rounds: usize,
    _verbose: u8,
    _timeout_secs: Option<u64>, // Placeholder for future use
) -> Result<()> {
    info!(
        "Generating {} prime number(s) of {} bits using {:?} for candidates and {:?} for testing.",
        quantity, bit_size, random_algorithm, primality_algorithm
    );

    for i in 0..quantity {
        let start_time = Instant::now();
        info!("Searching for prime #{}...", i + 1);

        // This inner loop continues until a prime number is found.
        loop {
            // Step 1: Generate a random number candidate of the correct size.
            let candidate = match random_algorithm {
                RandomAlgorithm::Xorshift => xorshift::generate_big_uint(bit_size),
                RandomAlgorithm::Lcg => lcg::generate_big_uint(bit_size),
            };
            trace!("Generated candidate: {}", candidate);

            // Step 2: Test the candidate for primality.
            let is_prime = match primality_algorithm {
                PrimalityAlgorithm::MillerRabin => {
                    miller_rabin::is_probably_prime(&candidate, rounds)
                }
                PrimalityAlgorithm::Fermat => fermat::is_probably_prime(&candidate, rounds),
            };

            // Step 3: If it's prime, print it and break the inner loop.
            if is_prime {
                let duration = start_time.elapsed();
                info!("Prime found:");
                println!("{}", candidate);
                debug!("Prime #{} took (took {:.2?})", i + 1, duration);
                break; // Exit the search loop to find the next prime (if any).
            } else {
                trace!("Candidate {} is composite. Retrying...", candidate);
            }
        } // End of the search loop
    } // End of the main loop for quantity

    Ok(())
}
