use num_bigint::BigUint;
use std::cell::Cell;
use std::time::{SystemTime, UNIX_EPOCH};

// Constants for the LCG from "Numerical Recipes" (Press et al., 2007) for 64-bit numbers.
// Multiplier `a`
const A: u64 = 6364136223846793005;
// Increment `c`
const C: u64 = 1442695040888963407;

// The state of our LCG is the previous number generated, also called the seed.
// We use a thread-local static variable to hold the state.
thread_local! {
    static SEED: Cell<u64> = Cell::new(0);
}

/// Generates a random BigUint of a specific bit size using a Linear Congruential Generator (LCG).
pub fn generate_big_uint(bit_size: u32) -> BigUint {
    SEED.with(|seed_cell| {
        let mut seed = seed_cell.get();

        // Seed the generator if it hasn't been seeded yet (state is 0).
        if seed == 0 {
            seed = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("Time went backwards")
                .as_nanos() as u64;
            // Ensure the initial seed is not zero.
            if seed == 0 {
                seed = 1;
            }
        }

        let num_chunks = (bit_size + 63) / 64;
        let mut result = BigUint::from(0u32);

        // Generate chunks of 64 bits and concatenate them.
        for _ in 0..num_chunks {
            // Apply the LCG formula: X_n+1 = (a * X_n + c) mod 2^64
            // The `wrapping_*` methods handle the modulo 2^64 automatically and efficiently.
            seed = seed.wrapping_mul(A).wrapping_add(C);

            let chunk = seed;
            result <<= 64;
            result |= BigUint::from(chunk);
        }

        // Save the updated state for the next call.
        seed_cell.set(seed);

        // Truncate the number to the exact bit size required.
        let total_bits = num_chunks * 64;
        if total_bits > bit_size {
            result >>= (total_bits - bit_size) as usize;
        }

        // Final adjustments for prime generation:
        // 1. Ensure the number has the most significant bit set.
        result.set_bit(bit_size as u64 - 1, true);

        // 2. Ensure the number is odd.
        if !result.bit(0) {
            result += 1u32;
        }

        result
    })
}
