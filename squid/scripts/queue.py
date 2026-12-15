# Solve every token layout: base tree + 4 locked-open trees. Skips files that exist.
import json,sys,time,itertools,subprocess,urllib.request,os
B='http://127.0.0.1:3737/api/preflop/'
OUT='/home/user/rangeview/'
def post(p,b=None):
    r=urllib.request.Request(B+p,data=json.dumps(b if b is not None else {}).encode(),headers={'Content-Type':'application/json'})
    try: return json.load(urllib.request.urlopen(r,timeout=3600))
    except urllib.error.HTTPError as e: raise RuntimeError(f"{p}: {e.read().decode()[:400]}")
def get(p): return json.load(urllib.request.urlopen(B+p,timeout=600))
def alive():
    try: get('status'); return True
    except Exception: return False
def ensure_server():
    if alive(): return
    subprocess.Popen(['./target/release/gto-server'],cwd='/home/user/gtopen',env={**os.environ,'SOLVER_THREADS':'4'},stdout=open('/tmp/server.log','a'),stderr=subprocess.STDOUT,start_new_session=True)
    for _ in range(30):
        time.sleep(1)
        if alive(): return
    raise RuntimeError('server did not start')
def base_cfg(tokens):
    cfg=json.load(open('/tmp/cfg6.json'))
    cfg['squid']={"rules":{"penalty":2,"max_tokens":1,"tokens":tokens}}
    if tokens[3]>0:
        cfg['size_rules']=[{"raise":1,"seat":3,"to":[3]},{"raise":2,"seat":4,"oop":False,"to":[10.5],"plus_callers":True}]+cfg['size_rules']
    else: cfg['limp_only_seats']=[3]
    return cfg
SIZES={3.5:(12,16,False),6:(18.5,24,True)}
def locked_cfg(tokens,seats,S):
    cfg=base_cfg(tokens); ip,oop,jam=SIZES[S]
    pre=[{"raise":1,"seat":s,"limped":False,"to":[S]} for s in seats]
    win=dict(facing_above=S-0.01,facing_max=S+0.01)
    pre+=[{"raise":2,"oop":False,"to":[ip],"plus_callers":True,**win},
          {"raise":2,"oop":True,"to":[oop],"plus_callers":True,"jam":jam,**win}]
    cfg['size_rules']=pre+cfg['size_rules']
    return cfg
lab=lambda a: a.get('label') if isinstance(a,dict) else str(a)
def solve_export(name,cfg,iters,locks,extra_meta):
    ensure_server()
    while get('status').get('state')=='running': time.sleep(3)
    post('spot',cfg)
    for path,pol in locks: post('lock',{"path":path,"policy":pol})
    t=time.time(); post('solve',{"iterations":iters}); time.sleep(5)
    while True:
        s=get('status')
        open('/tmp/queue.progress','w').write(f"{name} {s.get('iteration')} {round(time.time()-t)}s\n")
        if s.get('state')!='running': break
        time.sleep(10)
    secs=round(time.time()-t)
    recs=[]; q=[[]]
    while q:
        path=q.pop(0); n=post('node',{"path":path}); acts=[lab(a) for a in n['actions']]; k=','.join(map(str,path))
        if not acts: recs.append({"p":k,"t":1,"pot":round(n.get('pot',0),2)}); continue
        bp=n.get('branch_probability') or 0
        if path and bp<1e-4: continue
        recs.append({"p":k,"a":n['actor'],"acts":acts,"pot":round(n['pot'],2),"bp":round(bp,6),"s":[round(1000*x) for x in n['strategy']],"r":[round(1000*x) for x in n['reach']]})
        for i in range(len(acts)): q.append(path+[i])
    c=get('session')['config']
    meta={"meta":1,"name":name,**extra_meta,"positions":c['positions'],"cfg":{x:c.get(x) for x in ('stack','open_raises','raise_mults','raise_mults_oop','caller_extra','limp_only_seats','size_rules','no_cold_calls','max_raises','rake_pct','rake_cap','squid')},"iteration":s['iteration'],"gaps":s['gaps'],"seconds":secs}
    tmp=OUT+f'state-{name}.json.tmp'
    with open(tmp,'w') as f:
        f.write('[\n'+json.dumps(meta,separators=(',',':')))
        for r in recs: f.write(',\n'+json.dumps(r,separators=(',',':')))
        f.write('\n]\n')
    os.replace(tmp,OUT+f'state-{name}.json')
    print('done',name,secs,s['iteration'],round(max(s['gaps']),4),flush=True)
Z=[0.0]*169
def range_pol(base,p):
    n=base[p]; i=[j for j,a in enumerate(n['acts']) if a.startswith('Raise')][0]
    return {"call":Z,"raise":[n['s'][i*169+c]/1000 for c in range(169)],"jam":Z}
FOLD={"call":Z,"raise":Z,"jam":Z}
masks=[''.join('1' if i in c else '0' for i in range(5)) for k in range(4) for c in itertools.combinations(range(5),k)]
for m in masks:
    tokens=[int(x) for x in m]
    if not os.path.exists(OUT+f'state-m{m}.json'):
        solve_export(f'm{m}',base_cfg(tokens),3000,[],{})
    base={r['p']:r for r in json.load(open(OUT+f'state-m{m}.json'))[1:]}
    for who,seats in (('hjco',[0,1]),('btn',[2])):
        for S in (3.5,6):
            name=f'm{m}-{who}{str(S).replace(".","").rstrip("0") if S!=6 else "6"}'
            if os.path.exists(OUT+f'state-{name}.json'): continue
            locks=[([],range_pol(base,'')),([0],range_pol(base,'0'))] if who=='hjco' else [([],FOLD),([0],FOLD),([0,0],range_pol(base,'0,0'))]
            solve_export(name,locked_cfg(tokens,seats,S),1000,locks,{"locked":who,"open":S,"tokens":m})
print('ALL DONE',flush=True)
