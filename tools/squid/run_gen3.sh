#!/usr/bin/env bash
# Start the three-player flop generator for the Squid multiway fit.
#   tools/squid/run_gen3.sh PROCS THREADS
# PROCS solves run side by side, each on THREADS cores. Each solve of a
# typical single-raised three-way flop needs up to about 8 GB of RAM, so keep
# PROCS x 8 GB under the machine's free memory. Output: gen3_out/*.jsonl, one
# solved flop per line; stop any time with: pkill -f examples/gen3
set -euo pipefail
cd "$(dirname "$0")/../.."
PROCS=${1:-2}
THREADS=${2:-8}
cargo build --release --example gen3
mkdir -p gen3_out
host=$(hostname -s)
for i in $(seq 1 "$PROCS"); do
  seed=$(( $(date +%s) + i * 7919 ))
  RAYON_NUM_THREADS=$THREADS nohup ./target/release/examples/gen3 \
    tools/squid/gen3_templates.json "gen3_out/$host-$i-$seed.jsonl" "$seed" noraise 60 0.5 \
    > "gen3_out/$host-$i-$seed.log" 2>&1 &
  echo "started solver $i (seed $seed, $THREADS threads)"
done
echo "progress: wc -l gen3_out/*.jsonl ; logs: tail gen3_out/*.log"
