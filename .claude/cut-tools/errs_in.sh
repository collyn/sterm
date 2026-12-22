#!/bin/bash
# errs_in.sh FILE : print compiler errors for file (line: msg)
grep "^$1:" /tmp/claude-1000/s/733241877512/scratchpad/errs.txt | sed -E "s/^[^:]+:([0-9]+):[0-9]+: error(\[E[0-9]+\])?: /\1 /" | cut -c1-150 | sort -un
