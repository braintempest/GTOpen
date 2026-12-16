# Squid 5-max work (everything needed off the server)

- `fits/`: multiway realization fits. `fit_lean5.json` is current (88 no-raise + 86 raise-tree flop pairs, with the
  pocket-pair set-weighting fix of Dec 16; earlier fits under-rate pairs).
  Run the server with `MULTIWAY_FIT=squid/fits/fit_lean5.json`.
- `saves-fitL5/`: the 26 current solved (`saves-fitL2/`: same with the old fit) Preflop Lab sessions (`squid5-fitL5-m<HJ CO BTN SB BB>`, 1 = holds a token).
  Copy into `saves/preflop/` to load them. `saves/` holds the older fitL set.
- `rangeview-fitL5/` (`-fitL2/` old fit): node dumps of those 26 solves (input to `viewer/prep.py`).
- `viewer/`: the phone range viewer (`index.html` + `data/`), `prep.py` (state dumps -> data), `make_offline.py`
  (single-file offline copy), and the current offline file.
- `scripts/`: `cfg6.json` (Seb's 5-max squid tree), `runstate.py` / `run26.sh` (solve one / all 26 states via the
  local server API), benchmarks, postflop tests, and `sbspot.json` (SB vs CO open + BTN flat 3-way spot).
- Flop data from the server (gen3 no-raise, gen3_lean raise trees, gen3_sbspot) is on branch `squid-server-data`.
