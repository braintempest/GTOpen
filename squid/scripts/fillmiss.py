import json,sys,time,urllib.request
B='http://127.0.0.1:3737/api/preflop/'
def post(p,b=None):
    r=urllib.request.Request(B+p,data=json.dumps(b or {}).encode(),headers={'Content-Type':'application/json'})
    try: return json.load(urllib.request.urlopen(r,timeout=3600))
    except urllib.error.HTTPError as e: print(p,e.read().decode()[:400]); raise
def get(p): return json.load(urllib.request.urlopen(B+p,timeout=600))
st=sys.argv[1]; lockpath=json.loads(sys.argv[2]); iters=int(sys.argv[3])
ref={r['p']:r for r in json.load(open('/home/user/rangeview/state-fitL5-m00000.json'))[1:]}
key=','.join(map(str,lockpath)); rs=ref[key]['s']   # reference open range: same node in no-token state
raise_=[rs[169+k]/1000 for k in range(169)]
post('load',{"name":f"squid5-fitL5-m{st}"})
it0=get('status').get('iteration')
post('lock',{"path":lockpath,"policy":{"call":[0.0]*169,"raise":raise_,"jam":[0.0]*169}})
t=time.time(); post('solve',{"iterations":iters}); time.sleep(5)
while get('status').get('state')=='running': time.sleep(10)
s=get('status')
lab=lambda a: a.get('label') if isinstance(a,dict) else str(a)
recs=[]; q=[lockpath+[0]]
while q:
    path=q.pop(0); n=post('node',{"path":path}); acts=[lab(a) for a in n['actions']]; k=','.join(map(str,path))
    if not acts: recs.append({"p":k,"t":1,"pot":round(n.get('pot',0),2)}); continue
    bp=n.get('branch_probability') or 0
    if bp<1e-7: continue
    recs.append({"p":k,"a":n['actor'],"acts":acts,"pot":round(n['pot'],2),"bp":round(bp,6),"s":[round(1000*x) for x in n['strategy']],"r":[round(1000*x) for x in n['reach']],"filled":1})
    for i in range(len(acts)): q.append(path+[i])
json.dump(recs,open(f'/home/user/rangeview/fill-m{st}.json','w'))
print('done',st,key,it0,'->',s.get('iteration'),round(time.time()-t),'s',len(recs),'nodes',[round(g,4) for g in s['gaps']],flush=True)
