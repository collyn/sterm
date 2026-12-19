#!/usr/bin/env python3
"""Remove unresolved-import leaves reported in errs. usage: importfix.py CHECKLOG"""
import re,sys,collections
sys.path.insert(0,'/tmp/claude-1000/s/733241877512/scratchpad')
import importlib.util
spec=importlib.util.spec_from_file_location('up','/tmp/claude-1000/s/733241877512/scratchpad/useprune.py')
src=open('/tmp/claude-1000/s/733241877512/scratchpad/useprune.py').read().split("for f in sys.argv[1:]:")[0]
ns={}; exec(src,ns)
tokenize,parse,emit,use_re=ns['tokenize'],ns['parse'],ns['emit'],ns['use_re']

def prune_names(node,names):
    _,segs,child=node
    if segs and any(x in names for x in segs[-2:]) and not (child and child[0]=='group' and not any(x in names for x in segs)):
        return None
    if child and child[0]=='group':
        items=[prune_names(n,names) for n in child[1]]
        items=[n for n in items if n]
        if not items: return None
        return ('path',segs,('group',items))
    last = child[1] if child and child[0]=='as' else (segs[-1] if segs else None)
    if child and child[0]=='glob': return node
    if last in names or (segs and segs[-1] in names): return None
    return node

byfile=collections.defaultdict(lambda: collections.defaultdict(set))
for ln in open(sys.argv[1]):
    m=re.match(r'^(app/src[^:]+):(\d+):\d+: error\[E0432\]: unresolved imports? (.*)',ln)
    if not m: continue
    f,line,rest=m.group(1),int(m.group(2)),m.group(3)
    head=rest.split(': no ')[0].split(': could not')[0].split(': use of')[0]
    names={p.split('::')[-1] for p in re.findall(r'`([^`]+)`',head)}
    byfile[f][line]|=names
for f,d in byfile.items():
    path='/home/voidthrum/code2/sterm/'+f
    text=open(path).read()
    lines_at=[0]
    for l in text.split('\n'): lines_at.append(lines_at[-1]+len(l)+1)
    edits=[]
    for m in use_re.finditer(text):
        sl=text.count('\n',0,m.start())+1; el=text.count('\n',0,m.end()-1)+1
        names=set()
        for L,n in d.items():
            if sl<=L<=el: names|=n
        if not names: continue
        indent,attrs,vis,body=m.group(1),m.group(2),m.group(3) or '',m.group(4)
        toks=tokenize(body)
        if not toks: continue
        try: node,_=parse(toks,0)
        except IndexError: continue
        new=prune_names(node,names)
        rep='' if new is None else f"{indent}{attrs}{vis}use {emit(new)};\n"
        edits.append((m.start(),m.end(),rep))
    for s,e,r in sorted(edits,reverse=True):
        text=text[:s]+r+text[e:]
    if edits:
        open(path,'w').write(text); print('fixed',f,len(edits))
