//! Rust twin of tools/squid/fit_mw.py, for machines without Python.
//! `fit_mw OUT.json MAX_EXPLOIT FILE...` (prior 2.0, clip 0.3..1.8)
fn main() {
    const N: usize = 169;
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 4 {
        eprintln!("usage: fit_mw OUT.json MAX_EXPLOIT FILE...");
        std::process::exit(2);
    }
    let max_ex: f64 = a[2].parse().expect("max exploit");
    let prior = 2.0;
    let (lo, hi) = (0.3, 1.8);
    let mut sv = vec![vec![0f64; N]; 3];
    let mut se = vec![vec![0f64; N]; 3];
    let (mut flops, mut skipped) = (0u32, 0u32);
    let num = |v: &serde_json::Value| v.as_f64();
    for path in &a[3..] {
        let text = std::fs::read_to_string(path).expect("read");
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let Ok(d) = serde_json::from_str::<serde_json::Value>(line) else { continue };
            let ex = d["exploit_pct_pot"].as_f64().unwrap_or(f64::NAN);
            if !(ex.is_finite() && ex <= max_ex) {
                skipped += 1;
                continue;
            }
            let get = |key: &str, p: usize, k: usize| num(&d[key][p][k]);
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
                        sv[p][k] += r * v * scale;
                        se[p][k] += r * e;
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
    let round = |x: f64, d: i32| (x * 10f64.powi(d)).round() / 10f64.powi(d);
    let mut r = Vec::new();
    let mut pooled = Vec::new();
    for p in 0..3 {
        let rp = sv[p].iter().sum::<f64>() / se[p].iter().sum::<f64>();
        pooled.push(round(rp, 4));
        r.push((0..N).map(|k| round(((sv[p][k] + prior * rp) / (se[p][k] + prior)).clamp(lo, hi), 4)).collect::<Vec<_>>());
    }
    let support: Vec<Vec<f64>> = se.iter().map(|row| row.iter().map(|&x| round(x, 3)).collect()).collect();
    let out = serde_json::json!({"version": 1, "flops": flops, "skipped": skipped, "prior": prior,
        "pooled": pooled, "support": support, "r": r});
    std::fs::write(&a[1], out.to_string()).expect("write");
    println!("{flops} flops ({skipped} skipped) -> {}", a[1]);
    println!("pooled R by position (first, middle, last): {pooled:?}");
}
