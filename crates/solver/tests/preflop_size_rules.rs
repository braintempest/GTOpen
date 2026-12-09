//! Fixed raise sizes by spot (`size_rules`), limp-only seats and no cold
//! calls vs 3-bets: the 5-handed Squid tree's sizing.
use std::sync::{Arc, OnceLock};

use solver::preflop::{equity::EquityTable, PreflopConfig, PreflopSolver};

fn eq() -> Arc<EquityTable> {
    static EQ: OnceLock<Arc<EquityTable>> = OnceLock::new();
    EQ.get_or_init(|| Arc::new(EquityTable::build(100))).clone()
}

fn game(sb_limps: bool) -> PreflopConfig {
    let mut v = serde_json::json!({
        "positions":["HJ","CO","BTN","SB","BB"],"posts":[0,0,0,0.5,1.0],"stack":100.0,
        "open_raises":[2.5],"raise_mults":[3.8],"raise_mults_oop":[5.2],"caller_extra":1.0,
        "max_raises":4,"allin_threshold":0.45,"realization":"raw","no_cold_calls":true,
        "size_rules":[
            {"raise":1,"limped":true,"to":[6]},
            {"raise":2,"limped":true,"seat":3,"to":[20]},
            {"raise":3,"facing_max":13,"to":[26],"plus_callers":true},
            {"raise":3,"to":[],"jam":true},
            {"raise":4,"to":[],"jam":true}]
    });
    if sb_limps {
        v["limp_only_seats"] = serde_json::json!([3]);
    } else {
        let rules = v["size_rules"].as_array_mut().unwrap();
        rules.insert(0, serde_json::json!({"raise":1,"seat":3,"to":[3]}));
        rules.insert(1, serde_json::json!({"raise":2,"seat":4,"oop":false,"to":[10.5]}));
    }
    serde_json::from_value(v).unwrap()
}

/// Action labels at the node reached by these action kinds.
fn menu(s: &PreflopSolver, path: &[&str]) -> Vec<String> {
    let mut n = 0;
    for kind in path {
        let i = s.nodes[n]
            .actions
            .iter()
            .position(|a| a.kind == *kind)
            .unwrap_or_else(|| panic!("no {kind} at {path:?}"));
        n = s.child(n, i);
    }
    s.nodes[n].actions.iter().map(|a| a.label.clone()).collect()
}

const F: &str = "fold";

#[test]
fn the_small_blind_only_limps_and_the_limped_pot_has_its_own_sizes() {
    let s = PreflopSolver::new(game(true), eq()).unwrap();
    assert_eq!(menu(&s, &[F, F, F]), ["Fold", "Limp 1"]);
    assert_eq!(menu(&s, &[F, F, F, "call"]), ["Check", "Raise 6"]);
    assert_eq!(menu(&s, &[F, F, F, "call", "raise"]), ["Fold", "Call 6", "3-bet 20"]);
    // a 3-bet above 13 leaves call, jam or fold
    assert_eq!(
        menu(&s, &[F, F, F, "call", "raise", "raise"]),
        ["Fold", "Call 20", "All-in 100"]
    );
    // the small blind still 3-bets an open, out of position
    assert_eq!(menu(&s, &[F, F, "raise"]), ["Fold", "Call 2.5", "3-bet 13"]);
}

#[test]
fn four_bets_go_to_26_and_seats_that_have_not_acted_never_cold_call() {
    let s = PreflopSolver::new(game(true), eq()).unwrap();
    // BTN opens, BB 3-bets 13: BTN 4-bets to 26, then the 5-bet is a jam
    assert_eq!(menu(&s, &[F, F, "raise", F, "raise"]), ["Fold", "Call 13", "4-bet 26"]);
    assert_eq!(
        menu(&s, &[F, F, "raise", F, "raise", "raise"]),
        ["Fold", "Call 26", "All-in 100"]
    );
    // HJ opens, CO flats, BTN squeezes to 12: the blinds fold or cold 4-bet
    assert_eq!(menu(&s, &["raise", "call", "raise"]), ["Fold", "4-bet 26"]);
    // the flatter faces it after the opener and may call
    assert_eq!(
        menu(&s, &["raise", "call", "raise", F, F, F]),
        ["Fold", "Call 12", "4-bet 26"]
    );
    // SB squeezes BTN open + flat... BTN opens, SB flats, BB squeezes 13 + 2.5
    assert_eq!(
        menu(&s, &[F, F, "raise", "call"]),
        ["Fold", "Call 2.5", "3-bet 15.5"]
    );
    // above 13 the opener can only call, jam or fold
    assert_eq!(
        menu(&s, &[F, F, "raise", "call", "raise"]),
        ["Fold", "Call 15.5", "All-in 100"]
    );
}

#[test]
fn with_a_token_the_small_blind_opens_3_and_the_big_blind_3_bets_10_5() {
    let s = PreflopSolver::new(game(false), eq()).unwrap();
    assert_eq!(menu(&s, &[F, F, F]), ["Fold", "Raise 3"]);
    assert_eq!(menu(&s, &[F, F, F, "raise"]), ["Fold", "Call 3", "3-bet 10.5"]);
    assert_eq!(menu(&s, &[F, F, F, "raise", "raise"]), ["Fold", "Call 10.5", "4-bet 26"]);
    // the big blind is out of position to the button: still 13
    assert_eq!(menu(&s, &[F, F, "raise", F]), ["Fold", "Call 2.5", "3-bet 13"]);
}

#[test]
fn bad_rules_are_refused() {
    let mut cfg = game(true);
    cfg.size_rules[0].raise = 0;
    assert!(PreflopSolver::new(cfg, eq()).is_err());
    let mut cfg = game(true);
    cfg.limp_only_seats = vec![9];
    assert!(PreflopSolver::new(cfg, eq()).is_err());
}
