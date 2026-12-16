//! Rust twin of tools/squid/fit_mw.py, for machines without Python.
//! `fit_mw OUT.json MAX_EXPLOIT FILE...` (prior 2.0, clip 0.3..1.8)
//! Pairs are re-weighted to the true set rate; thin classes shrink toward
//! the same class in all positions times the position's pooled R.
//! Files after a `--lean` argument are re-solves of the same spots with
//! postflop raises (gen3 replay): each class's R is multiplied by its
//! measured lean / no-raise value gap (shrunk toward the position's gap).
use std::collections::HashMap;

type Scaled = HashMap<(u64, String), (Vec<Vec<Option<f64>>>, Vec<Vec<Option<f64>>>, Vec<Vec<f64>>)>;

fn scaled_lines(paths: &[String], max_ex: f64) -> Scaled {
    const N: usize = 169;
    let mut out = HashMap::new();
    for path in paths {
        let text = std::fs::read_to_string(path).expect("read");
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let Ok(d) = serde_json::from_str::<serde_json::Value>(line) else { continue };
            let ex = d["exploit_pct_pot"].as_f64().unwrap_or(f64::NAN);
            if !(ex.is_finite() && ex <= max_ex) {
                continue;
            }
            let grid = |key: &str| -> Vec<Vec<Option<f64>>> {
                (0..3).map(|p| (0..N).map(|k| d[key][p][k].as_f64()).collect()).collect()
            };
            let (val, eq) = (grid("value"), grid("eq"));
            let reach: Vec<Vec<f64>> = grid("reach").into_iter().map(|r| r.into_iter().map(|x| x.unwrap_or(0.0)).collect()).collect();
            let (mut tv, mut te) = (0.0, 0.0);
            for p in 0..3 {
                let w: f64 = (0..N).filter(|&k| val[p][k].is_some()).map(|k| reach[p][k]).sum();
                if w <= 0.0 {
                    continue;
                }
                tv += (0..N).filter_map(|k| val[p][k].map(|v| reach[p][k] * v)).sum::<f64>() / w;
                te += (0..N).filter_map(|k| eq[p][k].map(|v| reach[p][k] * v)).sum::<f64>() / w;
            }
            if tv <= 0.0 || te <= 0.0 {
                continue;
            }
            let sc = te / tv;
            let v = val.iter().map(|row| row.iter().map(|x| x.map(|y| y * sc)).collect()).collect();
            let key = (d["template"].as_u64().unwrap_or(u64::MAX), d["board"].as_str().unwrap_or("").to_string());
            out.insert(key, (v, eq, reach));
        }
    }
    out
}

fn main() {
    const N: usize = 169;
    const RANKS: &[u8] = b"23456789TJQKA";
    let set_p = 1.0 - (48.0 * 47.0 * 46.0) / (50.0 * 49.0 * 48.0);
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 4 {
        eprintln!("usage: fit_mw OUT.json MAX_EXPLOIT FILE...");
        std::process::exit(2);
    }
    let max_ex: f64 = a[2].parse().expect("max exploit");
    let split = a.iter().position(|x| x == "--lean").unwrap_or(a.len());
    let files: Vec<String> = a[3..split].to_vec();
    let lean_files: Vec<String> = a.get(split + 1..).map(|x| x.to_vec()).unwrap_or_default();
    let prior = 2.0;
    let (lo, hi) = (0.3, 1.8);
    // [p][k][hit]
    let mut sv = vec![vec![[0f64; 2]; N]; 3];
    let mut se = vec![vec![[0f64; 2]; N]; 3];
    let mut sr = vec![vec![[0f64; 2]; N]; 3];
    let (mut flops, mut skipped) = (0u32, 0u32);
    for path in &files {
        let text = std::fs::read_to_string(path).expect("read");
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let Ok(d) = serde_json::from_str::<serde_json::Value>(line) else { continue };
            let ex = d["exploit_pct_pot"].as_f64().unwrap_or(f64::NAN);
            if !(ex.is_finite() && ex <= max_ex) {
                skipped += 1;
                continue;
            }
            let board: Vec<u8> = d["board"].as_str().unwrap_or("").bytes().step_by(2).collect();
            let get = |key: &str, p: usize, k: usize| d[key][p][k].as_f64();
            let (mut tv, mut te) = (0.0, 0.0);
            for p in 0..3 {
                let w: f64 = (0..N).filter(|&k| get("value", p, k).is_some()).map(|k| get("reach", p, k).unwrap_or(0.0)).sum();
                if w <= 0.0 {
                    continue;
                }
                let r = |k| get("reach", p, k).unwrap_or(0.0);
                tv += (0..N).filter_map(|k| get("value", p, k).map(|v| r(k) * v)).sum::<f64>() / w;
                te += (0..N).filter_map(|k| get("eq", p, k).map(|v| r(k) * v)).sum::<f64>() / w;
            }
            if tv <= 0.0 || te <= 0.0 {
                skipped += 1;
                continue;
            }
            let scale = te / tv;
            for p in 0..3 {
                for k in 0..N {
                    let r = get("reach", p, k).unwrap_or(0.0);
                    if let (Some(v), Some(e), true) = (get("value", p, k), get("eq", p, k), r > 0.0) {
                        let hit = (k % 14 == 0 && board.contains(&RANKS[k / 14])) as usize;
                        sv[p][k][hit] += r * v * scale;
                        se[p][k][hit] += r * e;
                        sr[p][k][hit] += r;
                    }
                }
            }
            flops += 1;
        }
    }
    if flops == 0 {
        eprintln!("no usable flops");
        std::process::exit(1);
    }
    let cell = |p: usize, k: usize| -> (f64, f64) {
        let (v, e, r) = (sv[p][k], se[p][k], sr[p][k]);
        if k % 14 == 0 && r[0] > 0.0 && r[1] > 0.0 {
            // R = mean value / mean equity, each stratum's mean (per unit
            // reach) weighted by its true probability; returned as
            // (R * equity mass, equity mass) so the prior weight is unchanged
            let tot = e[0] + e[1];
            let mv = (1.0 - set_p) * v[0] / r[0] + set_p * v[1] / r[1];
            let me = (1.0 - set_p) * e[0] / r[0] + set_p * e[1] / r[1];
            (mv / me * tot, tot)
        } else {
            (v[0] + v[1], e[0] + e[1])
        }
    };
    let cells: Vec<Vec<(f64, f64)>> = (0..3).map(|p| (0..N).map(|k| cell(p, k)).collect()).collect();
    let pooled: Vec<f64> = (0..3)
        .map(|p| cells[p].iter().map(|c| c.0).sum::<f64>() / cells[p].iter().map(|c| c.1).sum::<f64>())
        .collect();
    let allv: f64 = cells.iter().flatten().map(|c| c.0).sum();
    let alle: f64 = cells.iter().flatten().map(|c| c.1).sum();
    let pooled_all = allv / alle;
    let round = |x: f64, d: i32| (x * 10f64.powi(d)).round() / 10f64.powi(d);
    let r: Vec<Vec<f64>> = (0..3)
        .map(|p| {
            (0..N)
                .map(|k| {
                    let cv: f64 = (0..3).map(|q| cells[q][k].0).sum();
                    let ce: f64 = (0..3).map(|q| cells[q][k].1).sum();
                    let cls = (cv + prior * pooled_all) / (ce + prior);
                    let pr = cls * pooled[p] / pooled_all;
                    let (v, e) = cells[p][k];
                    round(((v + prior * pr) / (e + prior)).clamp(lo, hi), 4)
                })
                .collect()
        })
        .collect();
    let mut r = r;
    let mut lean = serde_json::Value::Null;
    if !lean_files.is_empty() {
        let nr = scaled_lines(&files, max_ex);
        let ln = scaled_lines(&lean_files, max_ex);
        let mut l = vec![vec![0f64; N]; 3];
        let mut v = vec![vec![0f64; N]; 3];
        let mut e = vec![vec![0f64; N]; 3];
        let mut pairs = 0;
        for (key, (vl, _, _)) in &ln {
            let Some((vn, eq, reach)) = nr.get(key) else { continue };
            pairs += 1;
            for p in 0..3 {
                for k in 0..N {
                    if let (true, Some(a1), Some(b1), Some(q)) = (reach[p][k] > 0.0, vl[p][k], vn[p][k], eq[p][k]) {
                        l[p][k] += reach[p][k] * a1;
                        v[p][k] += reach[p][k] * b1;
                        e[p][k] += reach[p][k] * q;
                    }
                }
            }
        }
        let gap_prior = 2.0;
        let mut g = Vec::new();
        let mut gpool = Vec::new();
        for p in 0..3 {
            let (sl, sv2): (f64, f64) = (l[p].iter().sum(), v[p].iter().sum());
            let gp = if sv2 > 0.0 { sl / sv2 } else { 1.0 };
            gpool.push(round(gp, 4));
            let row: Vec<f64> = (0..N)
                .map(|k| {
                    let rn = if e[p][k] > 0.0 { (v[p][k] / e[p][k]).max(0.3) } else { 1.0 };
                    let num = l[p][k] + gap_prior * rn * gp;
                    let den = v[p][k] + gap_prior * rn;
                    if den > 0.0 { round((num / den).clamp(0.5, 2.0), 4) } else { gp }
                })
                .collect();
            for k in 0..N {
                r[p][k] = round((r[p][k] * row[k]).clamp(lo, hi), 4);
            }
            g.push(row);
        }
        println!("{pairs} lean pairs; pooled raise gap by position: {gpool:?}");
        lean = serde_json::json!({"pairs": pairs, "pooled_gap": gpool, "g": g});
    }
    let support: Vec<Vec<f64>> = cells.iter().map(|row| row.iter().map(|c| round(c.1, 3)).collect()).collect();
    let pooled_r: Vec<f64> = pooled.iter().map(|&x| round(x, 4)).collect();
    let mut out = serde_json::json!({"version": 1, "flops": flops, "skipped": skipped, "prior": prior,
        "pooled": pooled_r, "support": support, "r": r});
    if !lean.is_null() {
        out["lean"] = lean;
    }
    std::fs::write(&a[1], out.to_string()).expect("write");
    println!("{flops} flops ({skipped} skipped) -> {}", a[1]);
    println!("pooled R by position (first, middle, last): {pooled_r:?}");
}
