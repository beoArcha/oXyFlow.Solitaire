#!/usr/bin/env bash
# Temporary (P6-14), remove before the PR. Run from the repository root:
#   bash crates/core/src/solver/tests/sweep.sh 28,10,1,6,0,0,0,0,0,8,0 ...
# Weights W: per card away, per face-down card, per card above a face-down card, per card above the
# next foundation card, per empty column, per step taken (reward), per talon card, foundation
# imbalance, same-suit blockers, per step taken (penalty), kings not at the bottom of a column.
for w in "$@"; do
  W=$w cargo test -q --release -p oxysol-core --lib measure_klondike -- --ignored --nocapture --test-threads=1 2>&1 \
    | grep -E "^SUM|^error" | sed -E "s/ nodes [0-9]+//; s/SUM/$w/"
done
