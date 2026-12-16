//! Batch generator of exact three-player flop solves on the CPU, for fitting
//! how much of its equity each hand class realizes in a three-way pot.
//!
//! `gen3 templates.json out.jsonl SEED [noraise|lean] [MAX_ITERS] [TARGET_PCT]`
//!
//! Each line of `templates.json` (a JSON array) is a three-way flop spot from
//! a solved preflop tree: the three ranges in postflop order (169 class
//! weights), the pot and the stack behind, and a weight. Every example picks
//! a template (by square-root weight), deals a random flop, solves it and
//! appends one JSON line: the template, board, per-class value (fraction of
//! the pot), equity and reach for each player, the iterations and the
//! exploitability reached. Lines are appended one at a time, so the run can
//! be stopped and restarted any time (use a new SEED on restart).
use std::io::Write;
use std::sync::Arc;

use solver::{
    cards::card_to_string,
    datagen3::{class_values, Inputs3},
    multiway::{solver::Dealt, MwSolver, MwSpot},
    store::Storage,
};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 4 {
        eprintln!("usage: gen3 templates.json out.jsonl SEED [noraise|lean] [MAX_ITERS] [TARGET_PCT]");
        std::process::exit(2);
    }
    let templates: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(&a[1]).expect("templates")).expect("json");
    let mut rng = Rng(a[3].parse::<u64>().expect("seed").wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let noraise = a.get(4).map_or(true, |m| m != "lean");
    let max_iters: u32 = a.get(5).map_or(300, |x| x.parse().unwrap());
    let target: f64 = a.get(6).map_or(1.0, |x| x.parse().unwrap());
    let weights: Vec<f64> = templates.iter().map(|t| t["weight"].as_f64().unwrap().sqrt()).collect();
    let total: f64 = weights.iter().sum();
    let mut out = std::fs::OpenOptions::new().create(true).append(true).open(&a[2]).expect("out");
    // Optional 7th arg `replay=LIST:K:M`: solve the (template, board) pairs
    // of an earlier run's .jsonl files (LIST: paths separated by ';'), the
    // ones whose line number % M == K, then stop. Pairs a run already wrote
    // to OUT are skipped, so a restart resumes.
    let mut replay: Option<std::collections::VecDeque<(usize, String)>> = None;
    if let Some(spec) = a.get(7).and_then(|x| x.strip_prefix("replay=")) {
        let mut parts = spec.rsplitn(3, ':');
        let m: usize = parts.next().unwrap().parse().expect("M");
        let k: usize = parts.next().unwrap().parse().expect("K");
        let list = parts.next().expect("LIST");
        let done: std::collections::HashSet<(usize, String)> = std::fs::read_to_string(&a[2])
            .unwrap_or_default()
            .lines()
            .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
            .map(|v| (v["template"].as_u64().unwrap_or(0) as usize, v["board"].as_str().unwrap_or("").to_string()))
            .collect();
        let mut q = std::collections::VecDeque::new();
        let mut n = 0usize;
        for path in list.split(';') {
            for l in std::fs::read_to_string(path).unwrap_or_default().lines() {
                let Ok(v) = serde_json::from_str::<serde_json::Value>(l) else { continue };
                let pair = (v["template"].as_u64().unwrap_or(0) as usize, v["board"].as_str().unwrap_or("").to_string());
                if n % m == k && !done.contains(&pair) {
                    q.push_back(pair);
                }
                n += 1;
            }
        }
        eprintln!("replay: {} spots for this process", q.len());
        replay = Some(q);
    }
    loop {
        let (k, board) = if let Some(q) = replay.as_mut() {
            match q.pop_front() {
                Some(pair) => pair,
                None => {
                    eprintln!("replay done");
                    return;
                }
            }
        } else {
            let mut x = rng.unit() * total;
            let mut k = 0;
            while k + 1 < weights.len() && x >= weights[k] {
                x -= weights[k];
                k += 1;
            }
            let mut cards: Vec<u8> = Vec::new();
            while cards.len() < 3 {
                let c = (rng.next() % 52) as u8;
                if !cards.contains(&c) {
                    cards.push(c);
                }
            }
            (k, cards.iter().map(|&c| card_to_string(c.into())).collect::<String>())
        };
        let t = &templates[k];
        let range: [Vec<f32>; 3] = std::array::from_fn(|p| {
            t["range"][p].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect()
        });
        let ex = Inputs3 {
            job: 0,
            index: 0,
            board: board.clone(),
            pot_type: "srp".into(),
            pot_bb: t["pot_bb"].as_f64().unwrap(),
            stack_bb: t["stack_bb"].as_f64().unwrap(),
            rake_pct: 0.10,
            rake_cap_bb: 1.0,
            range,
            attempt: 0,
            pot_scale: 1.0,
        };
        let mut cfg = ex.spot_config();
        if noraise {
            cfg.tree.max_raises = 0;
            for p in 0..3 {
                for st in 0..3 {
                    cfg.tree.sizing[p][st].raise.clear();
                }
            }
        }
        eprintln!("spot {board} template {k} hands {:?}", ex.hand_counts());
        let t0 = std::time::Instant::now();
        let spot = match MwSpot::new(cfg) {
            Ok(s) => Arc::new(s),
            Err(e) => {
                eprintln!("skip {board}: {e}");
                continue;
            }
        };
        eprintln!("built in {:.1}s, {} entries", t0.elapsed().as_secs_f64(), spot.tree.data_size.iter().sum::<u64>());
        let start = std::time::Instant::now();
        let mut s = MwSolver::new(spot.clone(), Storage::Compressed);
        let pot = spot.tree.config.starting_pot;
        let mut exploit = f64::NAN;
        let mut it = 0;
        while it < max_iters {
            s.iterate();
            it += 1;
            if it % 50 == 0 || it == max_iters {
                let (_, gaps) = s.exploitability();
                exploit = gaps.iter().sum::<f64>() / 3.0 / pot * 100.0;
                eprintln!("{board} it {it} exploit {exploit:.2}% pot {:.0}s", start.elapsed().as_secs_f64());
                if exploit <= target {
                    break;
                }
            }
        }
        let w = &spot.weights;
        let reach = [&w[0][..], &w[1][..], &w[2][..]];
        let cfv: [Vec<f32>; 3] =
            std::array::from_fn(|p| s.node_values(0, p, reach, Dealt::default(), false));
        let v = class_values(&spot, &cfv);
        let line = serde_json::json!({
            "template": k, "src": t["src"], "path": t["path"], "seats": t["seats"],
            "board": board, "pot_bb": ex.pot_bb, "stack_bb": ex.stack_bb,
            "menu": if noraise { "noraise" } else { "lean3-v1" },
            "iterations": it, "exploit_pct_pot": exploit,
            "seconds": start.elapsed().as_secs_f64(),
            "value": v.value, "eq": v.eq, "reach": v.reach,
        });
        writeln!(out, "{line}").unwrap();
        out.flush().unwrap();
    }
}
