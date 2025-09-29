use num_bigint::BigUint;
use num_traits::{One, Zero};
use rand::{RngCore, rng};

/// Implementation of the Fermat Primality Test.
///
/// This test checks if a number `n` is likely prime by choosing `k` random bases `a`
/// and verifying if a^(n-1) ≡ 1 (mod n).
pub fn is_probably_prime(n: &BigUint, rounds: usize) -> bool {
    let zero = BigUint::zero();
    let one = BigUint::one();
    let two = BigUint::from(2u8);

    // 0 and 1 are not prime
    if *n == zero || *n == one {
        return false;
    }

    // 2 and 3 are prime
    if *n == two || *n == BigUint::from(3u8) {
        return true;
    }

    // Even numbers > 2 are composite
    if n % &two == zero {
        return false;
    }

    let n_minus_one = n - &one;
    let range = &n_minus_one - &one; // n-2

    let mut rng = rng();

    for _ in 0..rounds {
        // Generate random BigUint in [2, n-2]
        let a = generate_random_biguint_range(&mut rng, &two, &range);

        // Fermat check: a^(n-1) mod n
        let res = a.modpow(&n_minus_one, n);

        if res != one {
            return false; // definitely composite
        }
    }

    true // probably prime
}

/// Generates a random BigUint in the interval [low, high] (inclusive).
fn generate_random_biguint_range(rng: &mut impl RngCore, low: &BigUint, high: &BigUint) -> BigUint {
    use std::cmp::Ordering;

    assert!(low < high, "low must be less than high");

    // Calculate number of bytes needed
    let bytes_len = (high.bits() + 7) / 8; // bits -> bytes

    loop {
        let mut buf = vec![0u8; bytes_len as usize];
        rng.fill_bytes(&mut buf);
        let candidate = BigUint::from_bytes_be(&buf);

        // Reduce mod (high - low + 1) to fit inside the interval
        let range = high - low + BigUint::one();
        let value = &candidate % &range + low;

        match value.cmp(low) {
            Ordering::Less => continue,
            _ => return value,
        }
    }
}
