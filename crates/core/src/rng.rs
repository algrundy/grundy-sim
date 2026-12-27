//! Deterministic randomness. Same seed, same numbers, every time, on every machine.
//!
//! Moved in from `grundycraft/research/smallinv` (milestone M1).
//!
//! This is SplitMix64, a small, well-known generator. It isn't cryptographic and
//! doesn't need to be. What matters here is that a world is reproducible from its
//! seed, so a surprising result can always be regenerated and inspected.
//! (grundy-sim invariants 01–02 say the same thing.)
//!
//! Given, not an exercise: the interesting part is how the numbers get *used*.

#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng { state: seed }
    }

    /// The next raw 64-bit number.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A uniform number in [0, 1): every value equally likely, never exactly 1.
    pub fn next_f64(&mut self) -> f64 {
        // Use the top 53 bits, the precision of an f64.
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A uniform integer in 0..n.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_f64() * n as f64) as usize
    }

    /// True with probability `p`. "Flip a coin that lands heads p of the time."
    pub fn chance(&mut self, p: f64) -> bool {
        self.next_f64() < p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_numbers() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn chance_is_roughly_right() {
        let mut rng = Rng::new(7);
        let hits = (0..100_000).filter(|_| rng.chance(0.3)).count();
        let rate = hits as f64 / 100_000.0;
        assert!((rate - 0.3).abs() < 0.01, "got {rate}");
    }
}
