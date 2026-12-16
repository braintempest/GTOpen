//! Exact three-player flop solves of one fixed preflop spot (a /api/mw/spot
//! body without the board), with the lean3-v1 menu, for measuring one spot.
//!
//! `gen3sb spot.json boards.txt K M out.jsonl MAX_ITERS TARGET_PCT`
//!
//! Solves the boards (one per line, optional ` weight` after it) whose line
//! number % M == K and are not in OUT yet. The solve uses the spot's squid
//! bonuses. Each line written has the gen3 fields ("value" = chips only, the
//! squid-game strategies valued without the bonus, as the fit reads it) plus
//! "value_sq" (with the bonus) and "ev_bb_sq" / "ev_bb" (per class, gross bb
//! returned to the player from the flop on: value x pot).
use std::io::Write;
use std::sync::Arc;

use solver::{
    datagen::CHIPS_PER_BB,
    datagen3::{class_values, menu_tree3},
    multiway::{solver::Dealt, MwSolver, MwSpot, MwSpotConfig},
    store::Storage,
};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 8 {
        eprintln!("usage: gen3sb spot.json boards.txt K M out.jsonl MAX_ITERS TARGET_PCT");
        std::process::exit(2);
    }
    let body: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&a[1]).expect("spot")).expect("json");
    let k: usize = a[3].parse().unwrap();
    let m: usize = a[4].parse().unwrap();
    let max_iters: u32 = a[6].parse().unwrap();
    let target: f64 = a[7].parse().unwrap();
    let done: std::collections::HashSet<String> = std::fs::read_to_string(&a[5])
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .map(|v| v["board"].as_str().unwrap_or("").to_string())
        .collect();
    let boards: Vec<(String, f64)> = std::fs::read_to_string(&a[2])
        .expect("boards")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .enumerate()
        .filter(|(i, _)| i % m == k)
        .map(|(_, l)| {
            let mut it = l.split_whitespace();
            let b = it.next().unwrap().to_string();
            let w = it.next().map_or(1.0, |x| x.parse().unwrap());
            (b, w)
        })
        .filter(|(b, _)| !done.contains(b))
        .collect();
    eprintln!("{} boards for this process", boards.len());
    let pot = body["starting_pot"].as_f64().unwrap();
    let stack = body["stacks"][0].as_f64().unwrap();
    let rake = body["rake_pct"].as_f64().unwrap_or(10.0) / 100.0;
    let cap = body["rake_cap"].as_f64().unwrap_or(1.0);
    // the tree counts chips (CHIPS_PER_BB a bb); the bonuses are given in bb
    let squid: Vec<Vec<f64>> = serde_json::from_value::<Vec<Vec<f64>>>(body["squid"].clone())
        .expect("squid")
        .into_iter()
        .map(|r| r.into_iter().map(|x| x * CHIPS_PER_BB).collect())
        .collect();
    let ranges: [String; 3] = std::array::from_fn(|p| body["ranges"][p].as_str().unwrap().to_string());
    let mut out = std::fs::OpenOptions::new().create(true).append(true).open(&a[5]).expect("out");
    for (board, weight) in boards {
        let mk = |with_squid: bool| {
            let mut tree = menu_tree3(pot, stack, rake, cap);
            if with_squid {
                tree.squid = Some(squid.clone());
            }
            MwSpotConfig { board: board.clone(), ranges: ranges.clone(), tree, seats: None }
        };
        let t0 = std::time::Instant::now();
        let (spot_sq, spot_ch) = match (MwSpot::new(mk(true)), MwSpot::new(mk(false))) {
            (Ok(a), Ok(b)) => (Arc::new(a), Arc::new(b)),
            (Err(e), _) | (_, Err(e)) => {
                eprintln!("skip {board}: {e}");
                continue;
            }
        };
        assert_eq!(spot_sq.tree.nodes.len(), spot_ch.tree.nodes.len());
        eprintln!("spot {board} built in {:.1}s, {} entries", t0.elapsed().as_secs_f64(), spot_sq.tree.data_size.iter().sum::<u64>());
        let start = std::time::Instant::now();
        let mut s = MwSolver::new(spot_sq.clone(), Storage::Compressed);
        let mut exploit = f64::NAN;
        let mut it = 0;
        while it < max_iters {
            s.iterate();
            it += 1;
            if it % 50 == 0 || it == max_iters {
                let (_, gaps) = s.exploitability();
                exploit = gaps.iter().sum::<f64>() / 3.0 / (pot * CHIPS_PER_BB) * 100.0;
                eprintln!("{board} it {it} exploit {exploit:.2}% pot {:.0}s", start.elapsed().as_secs_f64());
                if exploit <= target {
                    break;
                }
            }
        }
        let values = |s: &MwSolver| {
            let w = &s.spot.weights;
            let reach = [&w[0][..], &w[1][..], &w[2][..]];
            let cfv: [Vec<f32>; 3] = std::array::from_fn(|p| s.node_values(0, p, reach, Dealt::default(), false));
            class_values(&s.spot, &cfv)
        };
        let vsq = values(&s);
        s.spot = spot_ch.clone();
        let vch = values(&s);
        let bb = |v: &Vec<Vec<Option<f32>>>| -> Vec<Vec<Option<f64>>> {
            v.iter().map(|r| r.iter().map(|x| x.map(|y| (y as f64 * pot * 1e4).round() / 1e4)).collect()).collect()
        };
        let vsq_v: Vec<Vec<Option<f32>>> = vsq.value.iter().cloned().collect();
        let vch_v: Vec<Vec<Option<f32>>> = vch.value.iter().cloned().collect();
        let line = serde_json::json!({
            "template": 1000, "src": "sbspot-m00000", "path": "HJf CO2.5 BTNc SBc BBf",
            "seats": body["seats"], "board": board, "board_weight": weight,
            "pot_bb": pot, "stack_bb": stack, "menu": "lean3-v1", "squid_bb": body["squid"],
            "iterations": it, "exploit_pct_pot": exploit,
            "seconds": start.elapsed().as_secs_f64(),
            "value": vch.value, "eq": vch.eq, "reach": vch.reach,
            "value_sq": vsq.value,
            "ev_bb": bb(&vch_v), "ev_bb_sq": bb(&vsq_v),
        });
        writeln!(out, "{line}").unwrap();
        out.flush().unwrap();
    }
    eprintln!("done");
}
