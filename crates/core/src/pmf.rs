//! Beliefs: a list of hypotheses, each with a probability.
//!
//! Moved in from `grundycraft/research/smallinv` (milestone M1), where it was
//! built through *Think Bayes* chapters 1–3. A distribution is something you can
//! *update* (Bayes) and something you can *draw from* (`sample`).

use crate::rng::Rng;
use std::fmt::Display;

#[derive(Debug, Clone)]
pub struct Pmf<H> {
    items: Vec<(H, f64)>,
}

impl<H: PartialEq + Clone + Display> Pmf<H> {
    pub fn uniform(hypotheses: &[H]) -> Self {
        let p = 1.0 / hypotheses.len() as f64;
        Pmf {
            items: hypotheses.iter().map(|h| (h.clone(), p)).collect(),
        }
    }

    pub fn from_probs(items: &[(H, f64)]) -> Self {
        let sum: f64 = items.iter().map(|(_, p)| p).sum();
        assert!(
            (sum - 1.0).abs() < 1e-9,
            "probabilities must add to 1, got {sum}"
        );
        assert!(
            items.iter().all(|(_, p)| *p >= 0.0),
            "probabilities can't be negative"
        );
        Pmf {
            items: items.to_vec(),
        }
    }

    pub fn prob(&self, h: &H) -> f64 {
        self.items
            .iter()
            .find(|(x, _)| x == h)
            .map(|(_, p)| *p)
            .unwrap_or(0.0)
    }

    pub fn items(&self) -> &[(H, f64)] {
        &self.items
    }

    /// Hypotheses sorted from most to least probable.
    pub fn ranked(&self) -> Vec<(H, f64)> {
        let mut v = self.items.clone();
        v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        v
    }

    /// One Bayesian update. Errors if the evidence is impossible under every
    /// hypothesis (the total is 0), because that means the model is wrong.
    pub fn update(&mut self, likelihood: impl Fn(&H) -> f64) -> Result<f64, String> {
        let unnorm: Vec<(H, f64)> = self
            .items
            .iter()
            .map(|(h, p)| (h.clone(), p * likelihood(h)))
            .collect();
        let total: f64 = unnorm.iter().map(|(_, u)| u).sum();
        // Written as `!(total > 0.0)` on purpose: it also catches NaN, which
        // `total <= 0.0` would let through.
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        if !(total > 0.0) {
            return Err(format!(
                "evidence is impossible under every hypothesis (total = {total})"
            ));
        }
        self.items = unnorm.into_iter().map(|(h, u)| (h, u / total)).collect();

        Ok(total)
    }

    // -----------------------------------------------------------------------
    // Exercise: sampling
    // -----------------------------------------------------------------------
    //
    // Draw one hypothesis at random, so that each comes up in proportion to its
    // probability. With [("a", 0.2), ("b", 0.8)], "b" should come up about 80%
    // of the time.
    //
    // The classic method: lay the probabilities end to end on a line from 0 to 1.
    //   a covers [0.0, 0.2)   b covers [0.2, 1.0)
    // Draw a uniform number u with `rng.next_f64()` and return whichever
    // hypothesis's stretch u lands in. Walk the list keeping a running total.
    //
    // Edge case: floating-point totals can add up to 0.9999999 instead of 1.
    // What should happen if u lands past the end of the running total?

    pub fn sample(&self, rng: &mut Rng) -> H {
        let u = rng.next_f64();
        let mut total = 0.0;
        for (h, p) in &self.items {
            total += p;
            if u < total {
                return h.clone();
            }
        }
        // Floating-point rounding can leave `total` slightly below 1.0.
        self.items
            .iter()
            .rfind(|(_, p)| *p > 0.0)
            .or_else(|| self.items.last())
            .expect("cannot sample from an empty Pmf")
            .0
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_errors_on_impossible_evidence() {
        let mut pmf = Pmf::uniform(&["a", "b"]);
        assert!(pmf.update(|_| 0.0).is_err());
    }

    #[test]
    fn sample_matches_probabilities() {
        let pmf = Pmf::from_probs(&[("a", 0.2), ("b", 0.8)]);
        let mut rng = Rng::new(1);
        let n = 100_000;
        let b = (0..n).filter(|_| pmf.sample(&mut rng) == "b").count();
        let rate = b as f64 / n as f64;
        assert!((rate - 0.8).abs() < 0.01, "got {rate}");
    }
}
