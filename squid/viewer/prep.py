import json,sys,os,itertools,glob
prefix=sys.argv[1]; src='/home/user/rangeview'; out='/home/user/viewer/data'
MIN_BP=1e-3
def quart(fr):
    u=[f*4 for f in fr]; fl=[int(x) for x in u]; rem=4-sum(fl)
    order=sorted(range(len(fr)),key=lambda i:-(u[i]-fl[i]))
    for i in order[:max(rem,0)]: fl[i]+=1
    return fl
# dominance: each class -> classes that are clearly stronger (same shape, one rank higher)
def cls(hi,lo,suited):
    if hi==lo: return hi*14
    return hi*13+lo if suited else lo*13+hi
STRONGER={}
for hi in range(13):
    for lo in range(hi+1):
        for su in ([True,False] if hi!=lo else [None]):
            k=cls(hi,lo,su); st=[]
            if hi==lo:
                if hi<12: st.append(cls(hi+1,hi+1,None))
            else:
                if lo+1<hi: st.append(cls(hi,lo+1,su))
                # a higher top card only counts as stronger when connectedness can't matter: no straight
                # draws either way (gap of 5+) or the top card becomes an ace
                if hi<12 and (hi-lo>=5 or hi+1==12): st.append(cls(hi+1,lo,su))
            STRONGER[k]=st
SWAPS=[0]
def monotone(rq,qs):
    # a weaker hand that continues while a stronger one pure-folds: the stronger takes its strategy
    changed=True
    while changed:
        changed=False
        for w in range(169):
            if not rq[w] or qs[w][0]==4: continue
            for st in STRONGER[w]:
                if rq[st] and qs[st][0]==4:
                    qs[w],qs[st]=qs[st],qs[w]; SWAPS[0]+=1; changed=True; break
for f in glob.glob(out+'/*.json'): os.remove(f)
index={}
for k in range(4):
    for c in itertools.combinations(range(5),k):
        bits=''.join('1' if i in c else '0' for i in range(5))
        f=f'{src}/state-{prefix}-m{bits}.json'
        if not os.path.exists(f): continue
        rows=json.load(open(f)); meta=rows[0]; nodes={}
        for r in rows[1:]:
            if 'acts' not in r or (r['p'] and r['bp']<MIN_BP): continue
            na=len(r['acts']); rqs=[]; qs=[]
            for h in range(169):
                rr=r['r'][h]/1000
                rqs.append(0 if rr<0.02 else max(1,round(rr*4)))
                fr=[r['s'][a*169+h]/1000 for a in range(na)]
                t=sum(fr) or 1
                qs.append(quart([x/t for x in fr]))
            if r['acts'][0]=='Fold': monotone(rqs,qs)
            enc=[str(rqs[h])+''.join(map(str,qs[h])) for h in range(169)]
            nodes[r['p']]=[r['a'],r['acts'],round(r['bp'],4),r['pot'],''.join(enc)]
        json.dump({"bits":bits,"iteration":meta.get('iteration'),"positions":meta['positions'],"nodes":nodes},open(f'{out}/{bits}.json','w'),separators=(',',':'))
        index[bits]=len(nodes)
json.dump({"prefix":prefix,"states":index},open(f'{out}/index.json','w'))
print(SWAPS[0],'swaps;',len(index),'states',sum(os.path.getsize(f) for f in glob.glob(out+'/*.json')),'bytes')
