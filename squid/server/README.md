# Squid 5-max: essentials from the solver server (RocketSolver)

This folder holds the small, essential pieces from the server (sent as text because the
server has no GitHub sign-in). The FULL data (88 no-raise + 88 raise-tree flop solves,
both SB-spot runs, logs, scripts) is in `squid-server-data.zip` / `.bundle`
(server commit 7c9ddc336), saved in the server's Claude Code session; it is not here yet.

- `cache/fit_lean4.json`: current best fit = 88 no-raise flops + 16 full-bonus SB-spot flops
  (chips-only values) + 86 raise-tree pairs (101 flops used, 3 skipped by the 3% cutoff).
  `fit_lean2.json` (in `squid/fits/`) is the same without the SB-spot flops.
- `src/gen3sb.rs`: solver for one fixed 3-way spot (an `/api/mw/spot` body) over a board list.
  Copy to `crates/solver/examples/` and build with `cargo build --release -p solver --example gen3sb`.
  Usage: `gen3sb spot.json boards.txt K M out.jsonl MAX_ITERS TARGET_PCT`. Squid bonuses in bb are
  multiplied by CHIPS_PER_BB (the tree counts 10 chips a bb).
- `SB_22-66_EV.txt`: SB vs CO open + BTN flat result (SB calls 22-66 profitably).
- The fit program and gen3 replay mode are already in this branch:
  `crates/solver/examples/fit_mw.rs`, `crates/solver/examples/gen3.rs`, `tools/squid/fit_mw.py`.

## Command lines (server, Windows)

```
cargo build --release -p solver --example gen3 --target-dir target-replay
cargo build --release -p solver --example fit_mw --target-dir target-fit
# no-raise runs, one per seed, 8 threads each
set RAYON_NUM_THREADS=8&& gen3.exe tools\squid\gen3_templates.json gen3_out\RocketSolver-N-SEED.jsonl SEED noraise 300 1.0
# raise-tree (lean3-v1) replays of the same spots
set RAYON_NUM_THREADS=8&& gen3.exe tools\squid\gen3_templates.json gen3_lean\lean-K.jsonl 1 lean 60 0.5 "replay=LIST:K:M"
# fit
fit_mw.exe cache\fit_lean2.json 3.0 <no-raise files> --lean <lean files>
fit_mw.exe cache\fit_lean4.json 3.0 <no-raise files + gen3_sbspot\sq-*.jsonl> --lean <lean files>
# SB spot study
set RAYON_NUM_THREADS=4&& gen3sb.exe spot.json boards.txt K 16 sq-K.jsonl 60 0.5   (K = 0..15)
```

The spot body is `squid/scripts/sbspot.json` (board filled in per flop).

## Full raw data (from Seb's server zip, Dec 16)
`DATA.md` is the server's own README for this folder. Raw flop solves: `gen3_out/` (no-raise), `gen3_lean/` (raise-tree replays), `gen3_sbspot/` (SB vs CO open + BTN flat study). `local-changes.patch` + `base-commit.txt` reproduce the server's working tree.
