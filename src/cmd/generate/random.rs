use crate::cmd::generate::RandomAlgorithm;
use crate::random::{lcg, xorshift}; // The modules with the actual logic
use anyhow::Result;
use log::{debug, info};
use std::time::Instant;

/// Handles the logic for generating a specified quantity of pseudorandom numbers.
pub async fn handle_random_generation(
    algorithm: RandomAlgorithm,
    bit_size: u32,
    quantity: u32,
    _verbose: u8, // The logger is configured globally, so this isn't needed here
    _timeout_secs: Option<u64>, // Placeholder for future use
) -> Result<()> {
    // Info level: General progress message, visible by default
    info!(
        "Generating {} random number(s) of {} bits using the {:?} algorithm.",
        quantity, bit_size, algorithm
    );

    for _ in 0..quantity {
        let start_time = Instant::now();

        // Step 1: Generate the number using the selected algorithm
        let random_number = match algorithm {
            RandomAlgorithm::Xorshift => xorshift::generate_big_uint(bit_size),
            RandomAlgorithm::Lcg => lcg::generate_big_uint(bit_size),
        };

        // Step 2: Print the generated number directly to standard output.
        // This provides clean, pipe-able output for scripting.
        info!("Generated new random number:");
        println!("{}", random_number);

        // Step 3: Log performance metrics at the debug level, visible with -v
        let duration = start_time.elapsed();
        debug!("Generation took {:.2?}", duration);
    }

    Ok(())
}
