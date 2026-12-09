//! Time one exact three-player flop solve on the CPU: `time3 spot.json iters`.
use std::sync::Arc;
use solver::{datagen3::{class_values, Inputs3}, multiway::{solver::Dealt, MwSolver, MwSpot}, store::Storage};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let iters: u32 = a[2].parse().unwrap();
    let range: [Vec<f32>; 3] = std::array::from_fn(|p| v["range"][p].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect());
    let ex = Inputs3 { job: 0, index: 0, board: v["board"].as_str().unwrap().into(), pot_type: "srp".into(),
        pot_bb: v["pot_bb"].as_f64().unwrap(), stack_bb: v["stack_bb"].as_f64().unwrap(), rake_pct: 0.10, rake_cap_bb: 1.0,
        range, attempt: 0, pot_scale: 1.0 };
    let mut cfg = ex.spot_config();
    let raises: u8 = a.get(3).map_or(1, |x| x.parse().unwrap());
    cfg.tree.max_raises = raises;
    if raises == 0 { for p in 0..3 { for st in 0..3 { cfg.tree.sizing[p][st].raise.clear(); } } }
    let spot = Arc::new(MwSpot::new(cfg).unwrap());
    let entries: u64 = spot.tree.data_size.iter().sum();
    println!("hands {:?} entries {} ({:.2} GB f32, x2-3 arenas?) nodes {}", ex.hand_counts().unwrap(), entries, entries as f64 * 4.0 / 1e9, spot.tree.nodes.len());
    if a.get(4).map_or(false, |x| x == "sizeonly") { return; }
    let storage = if a.get(5).map_or(false, |x| x == "c") { Storage::Compressed } else { Storage::F32 };
    let mut s = MwSolver::new(spot.clone(), storage);
    let t = std::time::Instant::now();
    for i in 0..iters {
        s.iterate();
        if true { let (_, gaps) = s.exploitability(); println!("it {} {:.1}s gaps {:?}", i + 1, t.elapsed().as_secs_f64(), gaps); }
    }
    let w = &spot.weights;
    let reach = [&w[0][..], &w[1][..], &w[2][..]];
    let cfv: [Vec<f32>; 3] = std::array::from_fn(|p| s.node_values(0, p, reach, Dealt::default(), false));
    let vals = class_values(&spot, &cfv);
    println!("{}", serde_json::to_string(&serde_json::json!({"value": vals.value, "eq": vals.eq})).unwrap().len());
}
