//! Determinism checks (invariants 01–02): the same seed gives the same results,
//! on every run and every machine.

use sim_core::pmf::Pmf;
use sim_core::rng::Rng;

#[test]
fn same_seed_same_sequence() {
    let mut a = Rng::new(42);
    let mut b = Rng::new(42);
    let xs: Vec<u64> = (0..1_000).map(|_| a.next_u64()).collect();
    let ys: Vec<u64> = (0..1_000).map(|_| b.next_u64()).collect();
    assert_eq!(xs, ys);
}

#[test]
fn different_seeds_differ() {
    let mut a = Rng::new(1);
    let mut b = Rng::new(2);
    assert_ne!(a.next_u64(), b.next_u64());
}

#[test]
fn known_values_never_change() {
    // Pinned outputs. If these change, every recorded world changes with them,
    // and that is a breaking change needing a decision record.
    let mut r = Rng::new(0);
    let first: Vec<u64> = (0..3).map(|_| r.next_u64()).collect();
    assert_eq!(first, PINNED_SEED_0);
}

// The first is SplitMix64's published reference output for seed 0
// (0xE220A8397B1DCDAF), so this also checks the generator is the standard one.
const PINNED_SEED_0: [u64; 3] = [
    16294208416658607535,
    7960286522194355700,
    487617019471545679,
];

#[test]
fn sampling_is_deterministic() {
    let pmf = Pmf::from_probs(&[("a", 0.2), ("b", 0.5), ("c", 0.3)]);
    let draws = |seed| {
        let mut rng = Rng::new(seed);
        (0..500).map(|_| pmf.sample(&mut rng)).collect::<Vec<_>>()
    };
    assert_eq!(draws(7), draws(7));
}

#[test]
fn updates_are_deterministic() {
    let run = || {
        let mut pmf = Pmf::uniform(&[1usize, 2, 3, 4]);
        pmf.update(|&h| if h % 2 == 0 { 0.7 } else { 0.2 }).unwrap();
        pmf.items().to_vec()
    };
    assert_eq!(run(), run());
}
