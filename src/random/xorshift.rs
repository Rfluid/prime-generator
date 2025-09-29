use num_bigint::BigUint;
use std::cell::Cell;
use std::time::{SystemTime, UNIX_EPOCH};

// Define the state for the xorshift128+ algorithm.
// It consists of two 128-bit unsigned integers.
#[derive(Clone, Copy)]
struct Xorshift128PlusState {
    a: u128,
    b: u128,
}

impl Xorshift128PlusState {
    /// Generates the next random u128 value.
    /// This is the core logic from Marsaglia's paper.
    fn next(&mut self) -> u128 {
        let mut t = self.a;
        let s = self.b;
        self.a = s;
        t ^= t << 23;
        t ^= t >> 17;
        t ^= s;
        t ^= s >> 26;
        self.b = t;
        t.wrapping_add(s)
    }
}

// Use a thread-local static variable to hold the state.
// This ensures each thread has its own independent random number generator.
thread_local! {
    static STATE: Cell<Xorshift128PlusState> = Cell::new(Xorshift128PlusState { a: 0, b: 0 });
}

/// Generates a random BigUint of a specific bit size using the xorshift128+ algorithm.
pub fn generate_big_uint(bit_size: u32) -> BigUint {
    STATE.with(|state_cell| {
        let mut state = state_cell.get();

        // Seed the generator if it hasn't been seeded yet (state is all zeros).
        if state.a == 0 && state.b == 0 {
            let seed = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("Time went backwards")
                .as_nanos();

            // A simple way to get two different non-zero seeds from one value.
            state.a = seed.wrapping_add(0x9e3779b97f4a7c15);
            state.b = seed.wrapping_mul(0xbf58476d1ce4e5b9);
        }

        let num_chunks = (bit_size + 127) / 128;
        let mut result = BigUint::from(0u32);

        // Generate chunks of 128 bits and concatenate them.
        for _ in 0..num_chunks {
            let chunk = state.next();
            result <<= 128;
            result |= BigUint::from(chunk);
        }

        // Save the updated state for the next call.
        state_cell.set(state);

        // Truncate the number to the exact bit size required.
        // For example, if 200 bits are requested, we generate 256 and then shift right by 56.
        let total_bits = num_chunks * 128;
        if total_bits > bit_size {
            result >>= (total_bits - bit_size) as usize;
        }

        // Final adjustments for prime generation:
        // 1. Ensure the number has the most significant bit set to guarantee its size.
        result.set_bit(bit_size as u64 - 1, true);

        // 2. Ensure the number is odd, as even numbers (except 2) cannot be prime.
        if !result.bit(0) {
            result += 1u32;
        }

        result
    })
}
