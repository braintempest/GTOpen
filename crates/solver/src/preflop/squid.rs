//! Squid Game bonuses: money a seat gains or loses outside the pot, decided
//! by who wins the hand.
//!
//! In Squid Game poker the winner of a hand takes a squid token (up to a
//! maximum per player). When every player but one holds a token, the player
//! without one pays every other player `penalty` bb per token they hold. A
//! hand therefore moves money that is settled later: winning it is worth more
//! than the pot, and someone else winning it can cost you.
//!
//! The engine sees this as a matrix `bonus[w][s]`, the bb seat `s` gains
//! (negative: loses) when seat `w` wins the hand. It is added to every
//! terminal on top of the chip result and is never raked:
//!
//! - **Fold-outs** pay `bonus[winner][s]` exactly.
//! - **Showdowns and flop leaves** treat the traverser's share of the pot
//!   (the value the continuation model gives it, rake taken off) as its chance
//!   of winning the hand, and split the rest evenly among the other live seats.
//!   That is a rough model: it is the study tool's accuracy, not an exact one.
//!
//! `SquidRules::bonus_matrix` fills the matrix from the table's token state by
//! assuming every future hand is won by a uniformly random player.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::equity::NUM_CLASSES;
use super::removal::conditioned_mass;
use super::{PreflopSolver, KIND_FOLD_WIN, KIND_POT_SHARE};

/// The squid settings of a game.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SquidConfig {
    /// `bonus[w][s]`: bb seat `s` gains when seat `w` wins the hand. One row
    /// and one column per seat. Worked out from `rules` when they are given.
    #[serde(default)]
    pub bonus: Vec<Vec<f64>>,
    /// The table's rules and token state, kept so the page can show them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<SquidRules>,
}

/// The rules of a squid round and where it stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SquidRules {
    /// bb the last player without a token pays per token another player holds.
    pub penalty: f64,
    /// The most tokens one player can hold (1 for plain squid).
    #[serde(default = "one")]
    pub max_tokens: u32,
    /// Tokens each seat holds now, one entry per seat.
    pub tokens: Vec<u32>,
}

fn one() -> u32 {
    1
}

/// Above this many seats or tokens the state count gets large.
const MAX_TOKENS: u32 = 6;

impl SquidRules {
    pub fn validate(&self, n: usize) -> Result<(), String> {
        if !self.penalty.is_finite() || self.penalty < 0.0 {
            return Err(format!("squid penalty must be finite and >= 0, got {}", self.penalty));
        }
        if self.max_tokens < 1 || self.max_tokens > MAX_TOKENS {
            return Err(format!("squid max_tokens must be 1 to {MAX_TOKENS}"));
        }
        if self.tokens.len() != n {
            return Err(format!("squid tokens must have one entry per seat ({n})"));
        }
        if let Some(t) = self.tokens.iter().find(|&&t| t > self.max_tokens) {
            return Err(format!("a seat holds {t} squid tokens, over the maximum of {}", self.max_tokens));
        }
        if self.tokens.iter().filter(|&&t| t == 0).count() < 2 {
            return Err("the squid round is over: fewer than two seats are without a token".into());
        }
        Ok(())
    }

    /// Each seat's expected settlement of the round, from the current tokens,
    /// when every later hand is won by a uniformly random player.
    pub fn values(&self) -> Vec<f64> {
        let mut memo = HashMap::new();
        values_of(&self.tokens, self.max_tokens, self.penalty, &mut memo)
    }

    /// `bonus[w][s]`: how much seat `s`'s expected settlement moves when seat
    /// `w` wins this hand (and takes a token if it can).
    pub fn bonus_matrix(&self) -> Vec<Vec<f64>> {
        let n = self.tokens.len();
        let mut memo = HashMap::new();
        let now = values_of(&self.tokens, self.max_tokens, self.penalty, &mut memo);
        (0..n)
            .map(|w| {
                if self.tokens[w] >= self.max_tokens {
                    return vec![0.0; n];
                }
                let mut next = self.tokens.clone();
                next[w] += 1;
                let after = values_of(&next, self.max_tokens, self.penalty, &mut memo);
                (0..n).map(|s| after[s] - now[s]).collect()
            })
            .collect()
    }
}

/// Settlement values by seat. Memoized on the sorted token counts (values
/// depend only on a seat's own count and the multiset of the others).
fn values_of(
    tokens: &[u32],
    max: u32,
    penalty: f64,
    memo: &mut HashMap<Vec<u32>, Vec<f64>>,
) -> Vec<f64> {
    let mut order: Vec<usize> = (0..tokens.len()).collect();
    order.sort_by_key(|&i| tokens[i]);
    let sorted: Vec<u32> = order.iter().map(|&i| tokens[i]).collect();
    let by_rank = sorted_values(&sorted, max, penalty, memo);
    let mut out = vec![0.0; tokens.len()];
    for (rank, &seat) in order.iter().enumerate() {
        out[seat] = by_rank[rank];
    }
    out
}

fn sorted_values(
    sorted: &[u32],
    max: u32,
    penalty: f64,
    memo: &mut HashMap<Vec<u32>, Vec<f64>>,
) -> Vec<f64> {
    if let Some(v) = memo.get(sorted) {
        return v.clone();
    }
    let n = sorted.len();
    let zeros = sorted.iter().filter(|&&t| t == 0).count();
    let v = if zeros <= 1 {
        // Settled: the player without a token (if any) pays the rest.
        let mut v: Vec<f64> = sorted.iter().map(|&t| penalty * t as f64).collect();
        if zeros == 1 {
            let total: u32 = sorted.iter().sum();
            v[0] = -penalty * total as f64;
        }
        v
    } else {
        // A hand won by a player at the maximum changes nothing, so the round
        // moves on with a winner drawn among the players below it.
        let movers: Vec<usize> = (0..n).filter(|&i| sorted[i] < max).collect();
        let mut v = vec![0.0; n];
        for &w in &movers {
            let mut next = sorted.to_vec();
            next[w] += 1;
            let after = values_of(&next, max, penalty, memo);
            // `after` is by position in `next`, which is `sorted` with one
            // count raised: positions are the same seats.
            for i in 0..n {
                v[i] += after[i] / movers.len() as f64;
            }
        }
        v
    };
    memo.insert(sorted.to_vec(), v.clone());
    v
}

impl SquidConfig {
    /// Work `bonus` out from `rules` when given, then check its shape.
    pub fn prepare(&mut self, n: usize) -> Result<(), String> {
        if let Some(rules) = &self.rules {
            rules.validate(n)?;
            // The rules decide the bonus whenever they are given (a save
            // reloads them exactly; floats through JSON may not).
            self.bonus = rules.bonus_matrix();
        }
        if self.bonus.len() != n || self.bonus.iter().any(|row| row.len() != n) {
            return Err(format!("squid bonus must be {n} rows of {n} amounts (or give rules)"));
        }
        if self.bonus.iter().flatten().any(|x| !x.is_finite()) {
            return Err("squid bonus amounts must be finite".into());
        }
        Ok(())
    }
}

impl PreflopSolver {
    /// Add the squid bonus to terminal values `out` for traverser `p`, which
    /// `chip_terminal_value` has just priced. `out` is per class, times the
    /// other seats' reach mass, as there.
    /// Raw showdown equity per class at a 3+-way pot-share leaf when the
    /// measured multiway realization prices it; None otherwise.
    fn squid_raw_equity(&self, node: usize, p: usize, reaches: &[Vec<f32>]) -> Option<Vec<f64>> {
        let nd = &self.nodes[node];
        let model = self.multiway.as_ref()?;
        if self.mw_fit.is_none()
            || !self.cfg.multiway_realization
            || nd.live.count_ones() < 3
            || !nd.side_pots.is_empty()
        {
            return None;
        }
        let mut dists: Vec<Vec<f32>> = Vec::new();
        for q in 0..self.n {
            if q != p && nd.live & (1 << q) != 0 {
                let s: f32 = reaches[q].iter().sum();
                if s > 0.0 {
                    dists.push(reaches[q].iter().map(|&x| x / s).collect());
                }
            }
        }
        if dists.is_empty() {
            return None;
        }
        Some(self.multiway_shares(model, &dists).iter().map(|&x| x as f64).collect())
    }

    pub(super) fn add_squid_bonus(
        &self,
        bonus: &[Vec<f64>],
        node: usize,
        p: usize,
        reaches: &[Vec<f32>],
        out: &mut [f32],
    ) {
        let nd = &self.nodes[node];
        // The same reach mass per class the chip value was weighted by.
        let mut mass = [1f64; NUM_CLASSES];
        if self.cfg.card_removal {
            let mut m = [0f64; NUM_CLASSES];
            for q in (0..self.n).filter(|&q| q != p) {
                conditioned_mass(&reaches[q], &mut m);
                for h in 0..NUM_CLASSES {
                    mass[h] *= m[h];
                }
            }
        } else {
            let mut plain = 1f64;
            for q in (0..self.n).filter(|&q| q != p) {
                plain *= reaches[q].iter().sum::<f32>() as f64;
            }
            mass = [plain; NUM_CLASSES];
        }
        match nd.kind {
            KIND_FOLD_WIN => {
                let b = bonus[nd.winner as usize][p];
                for h in 0..NUM_CLASSES {
                    out[h] += (mass[h] * b) as f32;
                }
            }
            KIND_POT_SHARE => {
                let others: Vec<usize> = (0..self.n)
                    .filter(|&q| q != p && nd.live & (1 << q) != 0)
                    .collect();
                if others.is_empty() {
                    return;
                }
                let other = others.iter().map(|&q| bonus[q][p]).sum::<f64>() / others.len() as f64;
                if nd.live & (1 << p) == 0 {
                    for h in 0..NUM_CLASSES {
                        out[h] += (mass[h] * other) as f32;
                    }
                    return;
                }
                let pot_eff = nd.pot - self.rake_of(nd.pot);
                let inv = nd.invested[p];
                let own = bonus[p][p];
                // With measured multiway realization the pot share prices
                // the money, not how often the hand wins the pot: a hand
                // that realizes 0.7 of its equity still wins about its
                // equity. The token goes by raw equity there.
                let raw = self.squid_raw_equity(node, p, reaches);
                for h in 0..NUM_CLASSES {
                    if !(mass[h] > 0.0) {
                        continue;
                    }
                    let share = if let Some(eq) = raw.as_ref() {
                        eq[h].clamp(0.0, 1.0)
                    } else if pot_eff > 0.0 {
                        ((out[h] as f64 / mass[h] + inv) / pot_eff).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    out[h] += (mass[h] * (share * own + (1.0 - share) * other)) as f32;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(tokens: Vec<u32>, max: u32) -> SquidRules {
        SquidRules { penalty: 2.0, max_tokens: max, tokens }
    }

    #[test]
    fn settlement_is_zero_sum_and_symmetric_at_the_start() {
        let v = rules(vec![0; 8], 1).values();
        let sum: f64 = v.iter().sum();
        assert!(sum.abs() < 1e-9, "{v:?}");
        assert!(v.iter().all(|x| x.abs() < 1e-9), "{v:?}");
    }

    #[test]
    fn two_left_without_a_token() {
        // 8 players, 6 hold a token: the next winner among the two is safe,
        // the other pays 2 bb to each of 7 holders.
        let r = rules(vec![1, 1, 1, 1, 1, 1, 0, 0], 1);
        let v = r.values();
        assert!((v[6] - (-6.0)).abs() < 1e-9, "{v:?}");
        assert!((v[0] - 2.0).abs() < 1e-9, "{v:?}");
        let b = r.bonus_matrix();
        assert!((b[6][6] - 8.0).abs() < 1e-9, "{b:?}");
        assert!((b[6][7] + 8.0).abs() < 1e-9, "{b:?}");
        assert!(b[0].iter().all(|x| x.abs() < 1e-9), "a holder's win moves nothing: {b:?}");
        for row in &b {
            assert!(row.iter().sum::<f64>().abs() < 1e-9, "zero-sum: {row:?}");
        }
    }

    #[test]
    fn progressive_tokens_are_worth_more() {
        let r = rules(vec![1, 0, 0, 0], 3);
        let b = r.bonus_matrix();
        assert!(b[0][0] > 0.0, "{b:?}");
        assert!(b[1][1] > b[0][0], "a first token beats another: {b:?}");
        for row in &b {
            assert!(row.iter().sum::<f64>().abs() < 1e-9, "zero-sum: {row:?}");
        }
    }

    #[test]
    fn prepare_checks_shapes() {
        let mut c = SquidConfig { bonus: vec![], rules: Some(rules(vec![0; 3], 1)) };
        c.prepare(3).unwrap();
        assert_eq!(c.bonus.len(), 3);
        let mut bad = SquidConfig { bonus: vec![vec![0.0; 2]; 3], rules: None };
        assert!(bad.prepare(3).is_err());
        let mut over = SquidConfig { bonus: vec![], rules: Some(rules(vec![1, 1, 0], 1)) };
        assert!(over.prepare(3).is_err());
    }
}
