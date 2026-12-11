#!/usr/bin/env python3
"""Fit the measured three-way realization from gen3 output.

    python3 tools/squid/fit_mw.py gen3_out/*.jsonl -o cache/multiway_fit.json

Each gen3 line is one solved three-player flop: per player (0 = first to act
postflop, 2 = last) and per hand class, the solved value as a fraction of the
pot, the showdown equity and the reach. A class realizes R = value / equity.
Lines are pooled per position as sum(reach * value) / sum(reach * equity),
after scaling each flop's values so the three ranges' values add up to their
equities (the rake taken postflop is charged by the preflop leaf itself).
Classes seen rarely are shrunk toward their position's pooled R.
"""
import argparse, glob, json, math, sys

N = 169

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("files", nargs="+")
    ap.add_argument("-o", "--out", default="cache/multiway_fit.json")
    ap.add_argument("--prior", type=float, default=2.0,
                    help="shrinkage weight, in reach x equity units")
    ap.add_argument("--max-exploit", type=float, default=1.0,
                    help="skip flops solved worse than this %% of the pot")
    ap.add_argument("--clip", type=float, nargs=2, default=(0.3, 1.8))
    a = ap.parse_args()

    paths = sorted({p for f in a.files for p in glob.glob(f)})
    sv = [[0.0] * N for _ in range(3)]
    se = [[0.0] * N for _ in range(3)]
    flops = skipped = 0
    for path in paths:
        for line in open(path):
            line = line.strip()
            if not line:
                continue
            try:
                d = json.loads(line)
            except json.JSONDecodeError:
                continue  # a line being written
            ex = d.get("exploit_pct_pot")
            if ex is None or not math.isfinite(ex) or ex > a.max_exploit:
                skipped += 1
                continue
            val, eq, reach = d["value"], d["eq"], d["reach"]
            # flop-level scale: range values should add up to range equities
            tv = te = 0.0
            for p in range(3):
                w = sum(reach[p][k] for k in range(N) if val[p][k] is not None)
                if w <= 0:
                    continue
                tv += sum(reach[p][k] * val[p][k] for k in range(N) if val[p][k] is not None) / w
                te += sum(reach[p][k] * eq[p][k] for k in range(N) if eq[p][k] is not None) / w
            if tv <= 0 or te <= 0:
                skipped += 1
                continue
            scale = te / tv
            for p in range(3):
                for k in range(N):
                    if val[p][k] is None or eq[p][k] is None or reach[p][k] <= 0:
                        continue
                    sv[p][k] += reach[p][k] * val[p][k] * scale
                    se[p][k] += reach[p][k] * eq[p][k]
            flops += 1
    if flops == 0:
        sys.exit("no usable flops")

    lo, hi = a.clip
    r, pooled = [], []
    for p in range(3):
        rp = sum(sv[p]) / sum(se[p])
        pooled.append(rp)
        row = [(sv[p][k] + a.prior * rp) / (se[p][k] + a.prior) for k in range(N)]
        r.append([round(min(hi, max(lo, x)), 4) for x in row])
    out = {"version": 1, "flops": flops, "skipped": skipped, "prior": a.prior,
           "pooled": [round(x, 4) for x in pooled],
           "support": [[round(x, 3) for x in se[p]] for p in range(3)], "r": r}
    with open(a.out, "w") as f:
        json.dump(out, f)
    print(f"{flops} flops ({skipped} skipped) -> {a.out}")
    print("pooled R by position (first, middle, last):", [round(x, 3) for x in pooled])

if __name__ == "__main__":
    main()
