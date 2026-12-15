import json,sys,time,urllib.request
B='http://127.0.0.1:3737/api/preflop/'
def post(p,b=None):
    r=urllib.request.Request(B+p,data=json.dumps(b or {}).encode(),headers={'Content-Type':'application/json'})
    return json.load(urllib.request.urlopen(r,timeout=3600))
def get(p): return json.load(urllib.request.urlopen(B+p,timeout=600))
name=sys.argv[1]; tokens=json.loads(sys.argv[2]); iters=int(sys.argv[3])
cfg=json.load(open('/tmp/cfg6.json'))
if tokens is None: cfg.pop('squid',None)
else: cfg['squid']={"rules":{"penalty":2,"max_tokens":1,"tokens":tokens}}
if tokens and tokens[3]>0:
    cfg['size_rules']=[{"raise":1,"seat":3,"to":[3]},{"raise":2,"seat":4,"oop":False,"to":[10.5],"plus_callers":True}]+cfg['size_rules']
else: cfg['limp_only_seats']=[3]
while get('status').get('state')=='running': time.sleep(3)
post('spot',cfg); t=time.time(); post('solve',{"iterations":iters}); time.sleep(5)
while True:
    s=get('status')
    open(f'/tmp/{name}.progress','w').write(f"{s.get('iteration')} {round(time.time()-t)}s\n")
    if s.get('state')!='running': break
    time.sleep(15)
secs=round(time.time()-t)
post('save',{"name":f"squid5-{name}"})
sess=get('session'); c=sess['config']
lab=lambda a: a.get('label') if isinstance(a,dict) else str(a)
recs=[]; q=[[]]
while q:
    path=q.pop(0); n=post('node',{"path":path}); acts=[lab(a) for a in n['actions']]; k=','.join(map(str,path))
    if not acts: recs.append({"p":k,"t":1,"pot":round(n.get('pot',0),2)}); continue
    bp=n.get('branch_probability') or 0
    if path and bp<1e-4: continue
    recs.append({"p":k,"a":n['actor'],"acts":acts,"pot":round(n['pot'],2),"bp":round(bp,6),"s":[round(1000*x) for x in n['strategy']],"r":[round(1000*x) for x in n['reach']]})
    for i in range(len(acts)): q.append(path+[i])
meta={"meta":1,"name":name,"positions":c['positions'],"cfg":{k:c.get(k) for k in ('stack','open_raises','raise_mults','raise_mults_oop','fourbet_mults','fourbet_mults_oop','caller_extra','limp_only_seats','size_rules','no_cold_calls','max_raises','rake_pct','rake_cap','squid')},"iteration":s['iteration'],"gaps":s['gaps'],"evs":s.get('evs'),"seconds":secs}
with open(f'/home/user/rangeview/state-{name}.json','w') as f:
    f.write('[\n'+json.dumps(meta,separators=(',',':')))
    for r in recs: f.write(',\n'+json.dumps(r,separators=(',',':')))
    f.write('\n]\n')
print('done',name,secs,s['iteration'],[round(g,4) for g in s['gaps']],flush=True)
