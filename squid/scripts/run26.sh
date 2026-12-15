#!/bin/bash
# all token layouts with 0-3 holders, HJ CO BTN SB BB bits
cd /home/user
for m in $(python3 -c "
import itertools
out=[]
for k in range(4):
    for c in itertools.combinations(range(5),k):
        out.append(''.join('1' if i in c else '0' for i in range(5)))
print(' '.join(out))"); do
  [ -f /home/user/rangeview/state-$1-m$m.json ] && continue
  t=$(python3 -c "print([int(x) for x in '$m'])")
  python3 /tmp/runstate.py $1-m$m "$t" 800 >> /tmp/run26-$1.log 2>&1
done
echo ALLDONE >> /tmp/run26-$1.log
