#!/usr/bin/env python3
"""Fit the measured three-way realization from gen3 output.

    python3 tools/squid/fit_mw.py gen3_out/*.jsonl -o cache/multiway_fit.json

Each gen3 line is one solved three-player flop: per player (0 = first to act
postflop, 2 = last) and per hand class, the solved value as a fraction of the
pot, the showdown equity and the reach. A class realizes R = value / equity.
Lines are pooled per position as sum(reach * value) / sum(reach * equity),
after scaling each flop's values so the three ranges' values add up to their
equities (the rake taken postflop is charged by the preflop leaf itself).
Pocket pairs are stratified by whether the board holds their rank (set or
better, 11.76% of flops) and re-weighted to that rate, so a sample that dealt
a pair few or many sets does not move it. Classes seen rarely are shrunk
toward the same class in the other positions scaled by the position's pooled
R (or the position's pooled R when the class was never seen).
"""
import argparse, glob, json, math, sys

N = 169
RANKS = "23456789TJQKA"
SET_P = 1 - (48 * 47 * 46) / (50 * 49 * 48)  # board holds one of the 2 outs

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
    # [p][k][hit] with hit = board holds the pair's rank (pairs only)
    sv = [[[0.0, 0.0] for _ in range(N)] for _ in range(3)]
    se = [[[0.0, 0.0] for _ in range(N)] for _ in range(3)]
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
            board_ranks = {d["board"][i] for i in range(0, len(d["board"]), 2)}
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
                    hit = 1 if k % 14 == 0 and RANKS[k // 14] in board_ranks else 0
                    sv[p][k][hit] += reach[p][k] * val[p][k] * scale
                    se[p][k][hit] += reach[p][k] * eq[p][k]
            flops += 1
    if flops == 0:
        sys.exit("no usable flops")

    lo, hi = a.clip

    def cell(p, k):
        """(value, equity) sums, pairs re-weighted to the true set rate."""
        v, e = sv[p][k], se[p][k]
        if k % 14 == 0 and e[0] > 0 and e[1] > 0:
            tot = e[0] + e[1]
            w = [(1 - SET_P) * tot / e[0], SET_P * tot / e[1]]
            return v[0] * w[0] + v[1] * w[1], tot
        return v[0] + v[1], e[0] + e[1]

    cells = [[cell(p, k) for k in range(N)] for p in range(3)]
    pooled = [sum(c[0] for c in cells[p]) / sum(c[1] for c in cells[p]) for p in range(3)]
    allv = sum(c[0] for row in cells for c in row)
    alle = sum(c[1] for row in cells for c in row)
    pooled_all = allv / alle
    r = []
    for p in range(3):
        row = []
        for k in range(N):
            cv = sum(cells[q][k][0] for q in range(3))
            ce = sum(cells[q][k][1] for q in range(3))
            # prior: the class's own R over all positions, moved by this position's factor
            cls = (cv + a.prior * pooled_all) / (ce + a.prior)
            prior = cls * pooled[p] / pooled_all
            v, e = cells[p][k]
            row.append(round(min(hi, max(lo, (v + a.prior * prior) / (e + a.prior))), 4))
        r.append(row)
    out = {"version": 1, "flops": flops, "skipped": skipped, "prior": a.prior,
           "pooled": [round(x, 4) for x in pooled],
           "support": [[round(cells[p][k][1], 3) for k in range(N)] for p in range(3)], "r": r}
    with open(a.out, "w") as f:
        json.dump(out, f)
    print(f"{flops} flops ({skipped} skipped) -> {a.out}")
    print("pooled R by position (first, middle, last):", [round(x, 3) for x in pooled])

if __name__ == "__main__":
    main()
