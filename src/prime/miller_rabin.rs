use num_bigint::BigUint;
use num_traits::{One, Zero};
use rand::{RngCore, rng};

/// Miller–Rabin probabilistic primality test.
/// Returns `true` if `n` is probably prime, `false` if composite.
pub fn is_probably_prime(n: &BigUint, rounds: usize) -> bool {
    let zero = BigUint::zero();
    let one = BigUint::one();
    let two = BigUint::from(2u8);
    let three = BigUint::from(3u8);

    // Trivial cases
    if *n == zero || *n == one {
        return false;
    }
    if *n == two || *n == three {
        return true;
    }
    // Even numbers > 2 are composite
    if n % &two == zero {
        return false;
    }

    // Write n - 1 as d * 2^s with d odd
    let mut d = n - &one;
    let mut s: u32 = 0;
    while &d % &two == zero {
        d = d >> 1u32; // divide by 2
        s += 1;
    }

    // Range for witness selection: [2, n-2]
    let low = two.clone();
    let high = n - &two; // n-2

    if high < low {
        // Shouldn't happen for n > 3, but be conservative
        return false;
    }

    // Use thread_rng here; you can replace with any RNG (OsRng, StdRng, SmallRng...)
    let mut rng = rng();

    'outer: for _ in 0..rounds {
        let a = generate_random_biguint_range(&mut rng, &low, &high);

        // x = a^d mod n
        let mut x = a.modpow(&d, n);

        if x == one || x == (n - &one) {
            continue 'outer; // this round is inconclusive -> try next base
        }

        for _r in 1..s {
            // x = x^2 mod n
            x = x.modpow(&two, n);

            if x == n - &one {
                continue 'outer; // next round
            }
            if x == one {
                // Non-trivial square root of 1 found -> composite
                return false;
            }
        }

        // If we finish the inner loop without finding n-1, composite
        return false;
    }

    // Passed all rounds -> probably prime
    true
}

/// Generates a uniform random BigUint in the inclusive interval [low, high].
///
/// Generic over any RNG that implements RngCore.
fn generate_random_biguint_range<R: RngCore + ?Sized>(
    rng: &mut R,
    low: &BigUint,
    high: &BigUint,
) -> BigUint {
    assert!(low <= high, "low must be <= high");

    // range_size = high - low + 1
    let range_size = high - low + BigUint::one();

    // number of bytes to represent high
    let bytes_len = ((high.bits() + 7) / 8) as usize;
    let bytes_len = if bytes_len == 0 { 1 } else { bytes_len };

    loop {
        // fill buffer with random bytes
        let mut buf = vec![0u8; bytes_len];
        rng.fill_bytes(&mut buf);

        // candidate from bytes
        let candidate = BigUint::from_bytes_be(&buf);

        // reduce into [0, range_size - 1] then shift by low
        let value = (&candidate % &range_size) + low;

        // value is guaranteed to be within [low, high]
        return value;
    }
}
