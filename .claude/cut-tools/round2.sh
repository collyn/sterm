#!/bin/bash
# import fix + strict removal round
S=/tmp/claude-1000/s/733241877512/scratchpad
cd /home/voidthrum/code2/sterm
CARGO_PROFILE_DEV_DEBUG=0 nice -n 10 cargo check -j 8 -p warp --message-format=short > $S/check.log 2>&1
python3 $S/importfix.py $S/check.log | wc -l | sed 's/^/imports fixed files: /'
grep -E "^app/src.*: error" $S/check.log | grep -v "E0432" > $S/errs.txt
echo "errors(non-import): $(wc -l < $S/errs.txt)"
cut -d: -f1 $S/errs.txt | sort -u | while read f; do
  lines=$(grep "^$f:" $S/errs.txt | cut -d: -f2 | sort -un | tr '\n' ' ')
  $S/rmunit/target/release/rmunit "$f" $lines 2>> $S/rm.log
done
