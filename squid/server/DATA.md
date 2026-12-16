# Squid 5-max: data from the solver server (RocketSolver)

Everything here was produced on the Windows solver server (2× Xeon 8573C,
64 threads, 512 GB) between 11 and 16 Dec 2026, and existed nowhere else.
The code these files came from is the `squid-bonus` checkout (base commit in
`base-commit.txt`) plus the local changes below.

## Contents

| Path | What |
|---|---|
| `gen3_out/RocketSolver-*.jsonl` | 88 three-way flop solves, **no-raise** menu (`gen3 ... noraise 300 1.0`, random template + flop). Logs/outs beside them. 4 files are empty (killed by the 12 Dec Windows Update reboot). |
| `gen3_lean/lean-0..11.jsonl` | The same 88 (template, board) pairs re-solved with the **lean3-v1** menu (raises): `gen3 ... lean 60 0.5 replay=LIST:K:M`. Each pair solved exactly once. `*.log`, `*.partN.log`, `*.before-reboot.log`, `*.first-start.log` are the run logs. |
| `gen3_lean/replay_src*/` | The spot lists the lean runs replayed (snapshots of the no-raise files). |
| `gen3_lean/rebalance/` | Spot lists and watcher scripts (`watch.ps1`, `watch2.ps1`, `watch3.ps1`, logs) used to move queued spots onto idle threads without losing or duplicating any. |
| `gen3_lean/raise_breakdown.ps1` | Raise effect (lean / no-raise realization) by hand category and position. |
| `gen3_sbspot/` | SB vs CO open + BTN flat study (5-max squid, no tokens, 100bb), 16 weighted flops (`boards.txt`, weight = share of all flops in the texture group / boards picked from it), spot in `spot.json`. See below. |
| `cache/fit_lean2.json` | Current fit: 88 no-raise flops + 86 lean pairs (2 lean flops above 3% exploit dropped). |
| `cache/fit_lean.json`, `fit_lean_nosupport.json` | 12 Dec fit (only 8 lean pairs). |
| `cache/fit_interim.json`, `fit_v2.json`, `fit_v3.json` | Earlier no-raise-only fits. |
| `src/fit_mw.rs` | The fit program (`crates/solver/examples/fit_mw.rs`, untracked on the server). |
| `src/gen3.rs` | gen3 with the `replay=` option (also in `local-changes.patch`). |
| `src/gen3sb.rs` | Solver for one fixed spot (a `/api/mw/spot` body) over a board list, built from the `squid-postflop` code. |
| `src/fit_mw.py` | Python twin of fit_mw (never run on the server). |
| `local-changes.patch` | `git diff HEAD` of the server's squid-bonus checkout. |

## Command lines

Build (in the squid-bonus checkout; separate target dirs so running exes are not replaced):

```
cargo build --release -p solver --example gen3 --target-dir target-replay
cargo build --release -p solver --example fit_mw --target-dir target-fit
```

No-raise runs (one per seed, 8 threads each):

```
set RAYON_NUM_THREADS=8&& target\release\examples\gen3.exe tools\squid\gen3_templates.json gen3_out\RocketSolver-N-SEED.jsonl SEED noraise 300 1.0
```

Lean replays:

```
set RAYON_NUM_THREADS=8&& target-replay\release\examples\gen3.exe tools\squid\gen3_templates.json gen3_lean\lean-K.jsonl 1 lean 60 0.5 "replay=LIST:K:M"
```

Fit (PowerShell):

```
$nr = (Get-ChildItem gen3_out\*.jsonl).FullName
$ln = (Get-ChildItem gen3_lean\lean-*.jsonl).FullName
target-fit\release\examples\fit_mw.exe cache\fit_lean2.json 3.0 @nr --lean @ln
```

SB spot study (copy `src/gen3sb.rs` to `crates/solver/examples/` of a `squid-postflop` checkout):

```
cargo build --release -p solver --example gen3sb --target-dir C:\work\target-sb2
set RAYON_NUM_THREADS=4&& gen3sb.exe spot.json boards.txt K 16 sq-K.jsonl 60 0.5     (K = 0..15)
```

## gen3_sbspot: two runs

* `sb-*.jsonl` (first run): **the squid bonus was 1/10 of its size** (the tree counts
  10 chips a bb and the bonuses were passed in bb), and the logged exploitability is
  10× too high (divided by the pot in bb, not chips). Treat it as the spot
  without the bonus; its `value` (chips) is valid fit data.
* `sq-*.jsonl` (second run, fixed build): bonus in bb × 10 chips, exploit in % of the pot.

Line fields: gen3's (`template` = 1000, `board`, `value`, `eq`, `reach`, `iterations`,
`exploit_pct_pot`, `seconds`) plus `board_weight`, `value_sq` (with the bonus),
`ev_bb` / `ev_bb_sq` (value × pot: gross bb returned to the player from the flop on).
`value` is the squid-game strategies valued in chips only. Player order is SB, CO, BTN.

## Results added 16 Dec

* `gen3_sbspot/sq-*.jsonl`: all 16 flops of the corrected run (full squid bonus), 60 iterations,
  exploitability 2.1-3.6% of the pot (8h8d3c 5.1%). `SB_22-66_EV.txt` (= `gen3_sbspot/sb_ev_summary.txt`)
  is SB's EV for 22-66 there; `gen3_sbspot/sb_run1_summary.txt` is the same for the first run.
  Script: `gen3_sbspot/sb_summary.ps1` (set-corrected rows reweight boards to the real 11.76% set rate).
* `gen3_sbspot/fitdata/sb-*-fixed.jsonl`: the first run with `exploit_pct_pot` divided by 10 (units fix).
* `cache/fit_lean3.json`: fit_lean2's command plus the 16 first-run flops as extra flops:
  `fit_mw.exe cache\fit_lean3.json 3.0 @(gen3_out\*.jsonl + gen3_sbspot\fitdata\*.jsonl) --lean @(gen3_lean\lean-*.jsonl)`
  (102 flops used, 2 above 3% exploit skipped).

Push from the server once signed in to GitHub: `git push -u origin squid-server-data` in C:\work\gtopen-data.
* `cache/fit_lean4.json`: same as fit_lean3 but with the 16 full-bonus flops (`gen3_sbspot\sq-*.jsonl`, chips-only `value`)
  instead of the first run (101 flops used, 3 above 3% exploit skipped). fit_lean3 uses the first run (bonus at 1/10, about no bonus).
