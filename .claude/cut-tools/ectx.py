#!/usr/bin/env python3
import sys,re,collections
f=sys.argv[1]; lo=int(sys.argv[2]); hi=int(sys.argv[3])
src=open('/home/voidthrum/code2/sterm/'+f).read().split('\n')
errs=collections.OrderedDict()
for ln in open('/tmp/claude-1000/s/733241877512/scratchpad/errs.txt'):
    m=re.match(r'^([^:]+):(\d+):\d+: error(?:\[E\d+\])?: (.*)',ln)
    if m and m.group(1)==f and lo<=int(m.group(2))<=hi:
        errs.setdefault(int(m.group(2)),m.group(3)[:70])
for l,msg in sorted(errs.items()):
    print(f"{l}: {src[l-1].rstrip()[:130]}   // {msg}")
