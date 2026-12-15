import json,urllib.request,time
B='http://127.0.0.1:3737/api/preflop/'
def post(p,b):
    r=urllib.request.Request(B+p,data=json.dumps(b).encode(),headers={'Content-Type':'application/json'})
    try: return json.load(urllib.request.urlopen(r,timeout=900))
    except urllib.error.HTTPError as e: print(e.read().decode()[:400]); raise
def get(p): return json.load(urllib.request.urlopen(B+p,timeout=600))
c={"positions":["CO","BTN","SB","BB"],"stack":200,"posts":[0,0,0.5,1],"splash":3.0,"limp":True,
 "open_raises":[2.5],"open_raises_by_seat":[[],[],[5.5],[]],"raise_mults":[4.0],"fourbet_mults":[2.2],"max_raises":4,"add_allin":True,"allin_threshold":0.450000001,
 "rake_pct":0,"rake_cap":0,"no_flop_no_drop":True,"realization":"leafnet","leaf_net":"v4","card_removal":True,
 "size_rules":[{"raise":1,"limped":True,"seat":3,"to":[5.5]},{"raise":2,"seat":2,"to":[22.5]},{"raise":2,"seat":3,"to":[22.5]}],
 "multiway_realization":True,"multiway_playability":0.0}
print(post('estimate',c).get('nodes'))
post('spot',c); t=time.time(); post('solve',{"iterations":800}); time.sleep(3)
while get('status')['state']=='running': time.sleep(3)
s=get('status'); print('iters',s['iteration'],round(time.time()-t),'s')
n=post('node',{"path":[0]}); print('CO',[a.get('label') if isinstance(a,dict) else a for a in n['actions']])
n=post('node',{"path":[0,0]}); print('BTN',[a.get('label') if isinstance(a,dict) else a for a in n['actions']])
for name,path in [('sb',[0,0,0]),('bb',[0,0,0,1])]:
    try:
        n=post('node',{"path":path}); print(name,n['actor'],[a.get('label') if isinstance(a,dict) else a for a in n['actions']])
        json.dump(n,open(f'/tmp/bvb_{name}.json','w'))
    except Exception as e: print(e)
