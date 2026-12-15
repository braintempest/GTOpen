import json,urllib.request,time,sys
B='http://127.0.0.1:3737/api/preflop/'
def post(p,b):
    r=urllib.request.Request(B+p,data=json.dumps(b).encode(),headers={'Content-Type':'application/json'})
    try: return json.load(urllib.request.urlopen(r,timeout=900))
    except urllib.error.HTTPError as e: print(e.read().decode()[:400]); raise
def get(p): return json.load(urllib.request.urlopen(B+p,timeout=600))
mw=sys.argv[1]=='1'; tag=sys.argv[2]
c={"positions":["CO","BTN","SB","BB"],"stack":200,"posts":[0,0,0.5,1],"splash":3.0,"limp":False,
 "open_raises":[2.5],"raise_mults":[4.0],"fourbet_mults":[2.2],"max_raises":4,"add_allin":True,"allin_threshold":0.450000001,
 "rake_pct":0,"rake_cap":0,"no_flop_no_drop":True,"realization":"leafnet","leaf_net":"v4","card_removal":True,
 "size_rules":[{"raise":2,"seat":2,"to":[22.5]},{"raise":2,"seat":3,"to":[22.5]}],
 "multiway_realization":mw,"multiway_playability":0.0}
post('spot',c); t=time.time(); post('solve',{"iterations":800}); time.sleep(3)
while get('status')['state']=='running': time.sleep(3)
s=get('status'); print('iters',s['iteration'],round(time.time()-t),'s')
for name,path in [('sb',[1,1]),('bb',[1,1,0])]:
    n=post('node',{"path":path}); print(name,n['actor'],[a.get('label') if isinstance(a,dict) else a for a in n['actions']])
    json.dump(n,open(f'/tmp/b200_{tag}_{name}.json','w'))
