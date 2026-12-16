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
    ap.add_argument("--lean", nargs="*", default=[],
                    help="re-solves of the same spots with postflop raises (gen3 replay): "
                         "each class's R is multiplied by its measured lean/no-raise gap")
    ap.add_argument("--gap-prior", type=float, default=2.0)
    a = ap.parse_args()

    paths = sorted({p for f in a.files for p in glob.glob(f)})
    lean_paths = sorted({p for f in a.lean for p in glob.glob(f)})
    # [p][k][hit] with hit = board holds the pair's rank (pairs only)
    sv = [[[0.0, 0.0] for _ in range(N)] for _ in range(3)]
    se = [[[0.0, 0.0] for _ in range(N)] for _ in range(3)]
    sr = [[[0.0, 0.0] for _ in range(N)] for _ in range(3)]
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
                    sr[p][k][hit] += reach[p][k]
            flops += 1
    if flops == 0:
        sys.exit("no usable flops")

    lo, hi = a.clip

    def cell(p, k):
        """(value, equity) sums, pairs re-weighted to the true set rate."""
        v, e, r = sv[p][k], se[p][k], sr[p][k]
        if k % 14 == 0 and r[0] > 0 and r[1] > 0:
            # R = mean value / mean equity, stratum means weighted by the true
            # set rate (not a mix of the strata's R); scaled to the equity mass
            tot = e[0] + e[1]
            mv = (1 - SET_P) * v[0] / r[0] + SET_P * v[1] / r[1]
            me = (1 - SET_P) * e[0] / r[0] + SET_P * e[1] / r[1]
            return mv / me * tot, tot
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
    gaps = None
    if lean_paths:
        gaps = lean_gaps(paths, lean_paths, a)
        for p in range(3):
            r[p] = [round(min(hi, max(lo, r[p][k] * gaps["g"][p][k])), 4) for k in range(N)]
    out = {"version": 1, "flops": flops, "skipped": skipped, "prior": a.prior,
           "pooled": [round(x, 4) for x in pooled],
           "support": [[round(cells[p][k][1], 3) for k in range(N)] for p in range(3)], "r": r}
    if gaps:
        out["lean"] = {"pairs": gaps["pairs"], "pooled_gap": gaps["pooled"], "g": gaps["g"]}
    with open(a.out, "w") as f:
        json.dump(out, f)
    print(f"{flops} flops ({skipped} skipped) -> {a.out}")
    print("pooled R by position (first, middle, last):", [round(x, 3) for x in pooled])
    if gaps:
        print(f"{gaps['pairs']} lean pairs; pooled raise gap by position:", gaps["pooled"])


def scaled_lines(paths, max_ex):
    """(template, board) -> (value scaled so range values add up to equities, eq, reach)."""
    out = {}
    for path in paths:
        for line in open(path):
            line = line.strip()
            if not line:
                continue
            try:
                d = json.loads(line)
            except json.JSONDecodeError:
                continue
            ex = d.get("exploit_pct_pot")
            if ex is None or not math.isfinite(ex) or ex > max_ex:
                continue
            val, eq, reach = d["value"], d["eq"], d["reach"]
            tv = te = 0.0
            for p in range(3):
                w = sum(reach[p][k] for k in range(N) if val[p][k] is not None)
                if w <= 0:
                    continue
                tv += sum(reach[p][k] * val[p][k] for k in range(N) if val[p][k] is not None) / w
                te += sum(reach[p][k] * eq[p][k] for k in range(N) if eq[p][k] is not None) / w
            if tv <= 0 or te <= 0:
                continue
            sc = te / tv
            v = [[None if x is None else x * sc for x in val[p]] for p in range(3)]
            out[(d.get("template"), d.get("board"))] = (v, eq, reach)
    return out


def lean_gaps(paths, lean_paths, a):
    """Per position and class: value with raises / value without, on the same spots."""
    nr = scaled_lines(paths, a.max_exploit)
    ln = scaled_lines(lean_paths, a.max_exploit)
    keys = [k for k in ln if k in nr]
    L = [[0.0] * N for _ in range(3)]
    V = [[0.0] * N for _ in range(3)]
    E = [[0.0] * N for _ in range(3)]
    for key in keys:
        (vn, eq, reach), (vl, _, _) = nr[key], ln[key]
        for p in range(3):
            for k in range(N):
                if reach[p][k] <= 0 or vn[p][k] is None or vl[p][k] is None or eq[p][k] is None:
                    continue
                L[p][k] += reach[p][k] * vl[p][k]
                V[p][k] += reach[p][k] * vn[p][k]
                E[p][k] += reach[p][k] * eq[p][k]
    g, pooled = [], []
    for p in range(3):
        gp = sum(L[p]) / sum(V[p]) if sum(V[p]) > 0 else 1.0
        pooled.append(round(gp, 4))
        row = []
        for k in range(N):
            rn = max(0.3, V[p][k] / E[p][k]) if E[p][k] > 0 else 1.0
            num = L[p][k] + a.gap_prior * rn * gp
            den = V[p][k] + a.gap_prior * rn
            row.append(round(min(2.0, max(0.5, num / den)) if den > 0 else gp, 4))
        g.append(row)
    return {"pairs": len(keys), "pooled": pooled, "g": g}


if __name__ == "__main__":
    main()
