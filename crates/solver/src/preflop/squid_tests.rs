//! Squid bonuses (squid.rs) on the preflop engine.

use std::sync::{Arc, OnceLock};

use super::{
    equity::{class_prob, EquityTable, NUM_CLASSES},
    *,
};

fn table() -> Arc<EquityTable> {
    static T: OnceLock<Arc<EquityTable>> = OnceLock::new();
    T.get_or_init(|| Arc::new(EquityTable::build(200))).clone()
}

fn four(squid: Option<serde_json::Value>, removal: bool) -> PreflopConfig {
    let mut j = serde_json::json!({
        "positions": ["CO", "BTN", "SB", "BB"], "posts": [0.0, 0.0, 0.5, 1.0], "stack": 30.0,
        "limp": true, "open_raises": [2.5], "raise_mults": [3.0], "max_raises": 3,
        "add_allin": true, "realization": "static", "card_removal": removal,
        "rake_pct": 10.0, "rake_cap": 1.0, "no_flop_no_drop": true
    });
    if let Some(s) = squid {
        j["squid"] = s;
    }
    serde_json::from_value(j).unwrap()
}

fn step(s: &PreflopSolver, node: usize, label: &str) -> usize {
    let nd = &s.nodes[node];
    let a = nd.actions.iter().position(|a| a.label.starts_with(label)).unwrap();
    s.child(node, a)
}

fn walk(s: &PreflopSolver, path: &[&str]) -> usize {
    path.iter().fold(0, |node, label| step(s, node, label))
}

fn weights(n: usize) -> Vec<Vec<f32>> {
    (0..n)
        .map(|p| {
            (0..NUM_CLASSES)
                .map(|h| class_prob(h) * ((h * 7 + p * 17) % 23 + 1) as f32 / 25.0)
                .collect()
        })
        .collect()
}

fn terminals(s: &PreflopSolver) -> Vec<usize> {
    (0..s.nodes.len()).filter(|&i| s.nodes[i].kind != KIND_ACTION).collect()
}

#[test]
fn a_zero_bonus_changes_nothing() {
    for removal in [false, true] {
        let plain = PreflopSolver::new(four(None, removal), table()).unwrap();
        let zero = serde_json::json!({ "bonus": vec![vec![0.0; 4]; 4] });
        let s = PreflopSolver::new(four(Some(zero), removal), table()).unwrap();
        let w = weights(4);
        let (mut a, mut b) = ([0f32; NUM_CLASSES], [0f32; NUM_CLASSES]);
        for t in terminals(&s) {
            for p in 0..4 {
                plain.terminal_value(t, p, &w, &mut a);
                s.terminal_value(t, p, &w, &mut b);
                assert_eq!(a, b);
            }
        }
    }
}

#[test]
fn a_fold_out_pays_the_winners_row_exactly() {
    let bonus: Vec<Vec<f64>> =
        (0..4).map(|w| (0..4).map(|s| (w * 4 + s) as f64 - 7.5).collect()).collect();
    let plain = PreflopSolver::new(four(None, false), table()).unwrap();
    let s = PreflopSolver::new(four(Some(serde_json::json!({ "bonus": bonus })), false), table())
        .unwrap();
    let t = walk(&s, &["Fold", "Raise 2.5", "Fold", "Fold"]);
    assert_eq!((s.nodes[t].kind, s.nodes[t].winner), (KIND_FOLD_WIN, 1));
    let w = weights(4);
    let (mut a, mut b) = ([0f32; NUM_CLASSES], [0f32; NUM_CLASSES]);
    for p in 0..4 {
        plain.terminal_value(t, p, &w, &mut a);
        s.terminal_value(t, p, &w, &mut b);
        let mass: f64 = (0..4)
            .filter(|&q| q != p)
            .map(|q| w[q].iter().sum::<f32>() as f64)
            .product();
        for h in 0..NUM_CLASSES {
            let want = a[h] as f64 + mass * bonus[1][p];
            assert!((b[h] as f64 - want).abs() < 1e-4, "seat {p}: {} vs {want}", b[h]);
        }
    }
}

#[test]
fn a_showdown_pays_the_own_bonus_by_pot_share() {
    let mut bonus = vec![vec![0.0; 4]; 4];
    bonus[1][1] = 10.0;
    let plain = PreflopSolver::new(four(None, false), table()).unwrap();
    let s = PreflopSolver::new(four(Some(serde_json::json!({ "bonus": bonus })), false), table())
        .unwrap();
    let t = walk(&s, &["Fold", "Raise 2.5", "Fold", "Call"]);
    let nd = &s.nodes[t];
    assert_eq!(nd.kind, KIND_POT_SHARE);
    let w = weights(4);
    let (mut a, mut b) = ([0f32; NUM_CLASSES], [0f32; NUM_CLASSES]);
    plain.terminal_value(t, 1, &w, &mut a);
    s.terminal_value(t, 1, &w, &mut b);
    let mass: f64 = [0, 2, 3].iter().map(|&q| w[q].iter().sum::<f32>() as f64).product();
    let pot_eff = nd.pot - s.rake_of(nd.pot);
    for h in 0..NUM_CLASSES {
        let share = ((a[h] as f64 / mass + nd.invested[1]) / pot_eff).clamp(0.0, 1.0);
        let want = a[h] as f64 + mass * share * 10.0;
        assert!((b[h] as f64 - want).abs() < 1e-3, "{h}: {} vs {want}", b[h]);
    }
    // AA wins the bonus more often than 72o
    let gain = |h: usize| b[h] - a[h];
    let aa = equity::class_index(12, 12, false);
    let trash = equity::class_index(5, 0, false);
    assert!(gain(aa) > gain(trash));
}

fn fold_rate(s: &PreflopSolver, node: usize) -> f64 {
    let strat = s.average_strategy(node);
    let fold = s.nodes[node].actions.iter().position(|a| a.label.starts_with("Fold")).unwrap();
    (0..NUM_CLASSES).map(|h| class_prob(h) as f64 * strat[fold * NUM_CLASSES + h] as f64).sum()
}

#[test]
fn a_seat_that_needs_a_token_plays_more_hands() {
    // CO and BB are the last two without a token: whoever of them wins a
    // hand is safe and the other pays 2 bb to each of the three holders.
    // Now each is -2 on average (+2 or -6); winning makes it +2.
    let rules = serde_json::json!({ "rules": { "penalty": 2.0, "tokens": [0, 1, 1, 0] } });
    let mut plain = PreflopSolver::new(four(None, false), table()).unwrap();
    let mut s = PreflopSolver::new(four(Some(rules), false), table()).unwrap();
    let b = &s.cfg.squid.as_ref().unwrap().bonus;
    assert!((b[0][0] - 4.0).abs() < 1e-9 && (b[0][3] + 4.0).abs() < 1e-9, "{b:?}");
    for _ in 0..300 {
        plain.iterate();
        s.iterate();
    }
    let (before, after) = (fold_rate(&plain, 0), fold_rate(&s, 0));
    assert!(after < before - 0.1, "CO folds {before:.3} without squid, {after:.3} with");
}

#[test]
fn refused_with_icm_and_with_a_bad_shape() {
    let mut c = four(Some(serde_json::json!({ "bonus": vec![vec![0.0; 4]; 4] })), false);
    c.rake_pct = 0.0;
    c.icm = Some(serde_json::from_value(serde_json::json!({ "payouts": [50, 30, 20] })).unwrap());
    assert!(PreflopSolver::new(c, table()).err().unwrap().contains("ICM"));
    let c = four(Some(serde_json::json!({ "bonus": vec![vec![0.0; 3]; 4] })), false);
    assert!(PreflopSolver::new(c, table()).is_err());
    let c = four(Some(serde_json::json!({ "rules": { "penalty": 2.0, "tokens": [1, 1, 1, 0] } })), false);
    assert!(PreflopSolver::new(c, table()).err().unwrap().contains("over"));
}

#[test]
fn saves_in_its_own_format_and_loads_back() {
    let rules = serde_json::json!({ "rules": { "penalty": 2.0, "max_tokens": 2, "tokens": [0, 1, 0, 0] } });
    let path = std::env::temp_dir().join(format!("gtopen-squid-{}.gtop", std::process::id()));
    let mut s = PreflopSolver::new(four(Some(rules), false), table()).unwrap();
    s.iterate();
    s.save_game(path.to_str().unwrap()).unwrap();
    assert!(std::fs::read(&path).unwrap().starts_with(b"GTOPREFLOPB\n"));
    let mut loaded = PreflopSolver::load_game(path.to_str().unwrap(), table()).unwrap();
    assert_eq!(loaded.cfg.squid, s.cfg.squid);
    s.iterate();
    loaded.iterate();
    assert_eq!(s.arena_snapshot(), loaded.arena_snapshot());
    std::fs::remove_file(path).unwrap();
}

/// The learned flop values are about chips: a squid bonus must not leak into
/// the corrections (it once did through the blocker shift, which cancelled
/// the bonus at every heads-up flop).
#[test]
fn learned_flop_corrections_ignore_the_bonus() {
    let corrections = |squid: Option<serde_json::Value>| {
        let mut c = four(squid, true);
        c.realization = "leafnet".into();
        let mut s = PreflopSolver::new(c, table()).unwrap();
        assert!(s.refresh_leaf_values().unwrap().priced > 3);
        s.leaf_terminals().unwrap().2.to_vec()
    };
    let plain = corrections(None);
    let squid = corrections(Some(serde_json::json!({ "rules": { "penalty": 2.0, "tokens": [0, 1, 1, 0] } })));
    let worst = plain.iter().zip(&squid).map(|(x, y)| (x - y).abs()).fold(0f32, f32::max);
    assert!(worst < 1e-6, "corrections moved by {worst} of the pot");
}
