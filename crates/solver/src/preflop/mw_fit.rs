//! Measured three-way realization, fitted from solved three-player flops
//! (examples/gen3.rs -> tools/squid/fit_mw.py -> cache/multiway_fit.json).
//!
//! `r[pos][class]` is how much of its showdown equity a class realizes in a
//! three-way pot, for the first (pos 0), middle (1) and last (2) seat to act
//! postflop, pooled over every solved flop: sum(value) / sum(equity), where
//! value is the class's solved EV as a fraction of the pot. A preflop leaf
//! with 3+ live seats weights each seat's equity by its r and renormalizes,
//! so the shares still add up to the pot. 4+ way pots map the first and last
//! live seats to pos 0 and 2 and everyone between to 1.
use super::equity::NUM_CLASSES;

#[derive(Debug, Clone)]
pub struct MultiwayFit {
    pub r: [Vec<f32>; 3],
    pub flops: u32,
}

impl MultiwayFit {
    pub fn load(path: &str) -> Result<MultiwayFit, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let v: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
        if v.get("version").and_then(|x| x.as_i64()) != Some(1) {
            return Err(format!("{path}: expected multiway fit version 1"));
        }
        let rows = v
            .get("r")
            .and_then(|x| x.as_array())
            .filter(|a| a.len() == 3)
            .ok_or_else(|| format!("{path}: r must hold 3 rows"))?;
        let mut r: [Vec<f32>; 3] = Default::default();
        for (k, row) in rows.iter().enumerate() {
            let vals: Vec<f32> = row
                .as_array()
                .ok_or_else(|| format!("{path}: r[{k}] is not an array"))?
                .iter()
                .map(|x| x.as_f64().unwrap_or(f64::NAN) as f32)
                .collect();
            if vals.len() != NUM_CLASSES || vals.iter().any(|x| !(x.is_finite() && *x > 0.0)) {
                return Err(format!("{path}: r[{k}] needs 169 positive numbers"));
            }
            r[k] = vals;
        }
        let flops = v.get("flops").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
        Ok(MultiwayFit { r, flops })
    }

    /// MULTIWAY_FIT env, then cache/ from the CWD, then relative to the crate.
    pub fn load_default() -> Result<MultiwayFit, String> {
        if let Ok(p) = std::env::var("MULTIWAY_FIT") {
            return Self::load(&p);
        }
        Self::load("cache/multiway_fit.json").or_else(|_| Self::load("../../cache/multiway_fit.json"))
    }

    /// Row for the seat at `rank` among `live` seats in postflop order.
    pub fn row(&self, rank: usize, live: usize) -> &[f32] {
        let k = if rank == 0 {
            0
        } else if rank + 1 >= live {
            2
        } else {
            1
        };
        &self.r[k]
    }
}
