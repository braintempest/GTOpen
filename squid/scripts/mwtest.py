import json,urllib.request,time,sys
B='http://127.0.0.1:3737/api/mw/'
def post(p,b=None):
    r=urllib.request.Request(B+p,data=json.dumps(b or {}).encode(),headers={'Content-Type':'application/json'})
    try: return json.load(urllib.request.urlopen(r,timeout=900))
    except urllib.error.HTTPError as e: print(p,e.read().decode()[:400]); raise
def get(p): return json.load(urllib.request.urlopen(B+p,timeout=600))
r=json.load(open('/tmp/exports.json'))[1]
tag=sys.argv[2]
sz=[{"bet":"50","raise":""},{"bet":"75","raise":""},{"bet":"75","raise":""}]
req={"board":sys.argv[3],"ranges":r['ranges'],"starting_pot":r['pot_bb'],"stacks":r['stacks_bb'],"sizes":sz,
     "rake_pct":r['rake_pct'],"rake_cap":r['rake_cap'],"max_raises":0,"allin_threshold":85,"add_allin":False,"seats":r['positions']}
if tag=='squid': req['squid']=r['squid']
info=post('spot',req); print({k:v for k,v in info.items() if k!='spot_request'} if isinstance(info,dict) else info, flush=True)
if sys.argv[1]=='0': sys.exit()
t=time.time(); post('solve',{"max_iterations":int(sys.argv[1]),"target_exploit_pct":1.0})
time.sleep(2)
while get('status').get('state')=='running': time.sleep(3)
st=get('status')
def freq(n):
    acts=[a['label'] for a in n['actions']]; pl=n['player']; hs=n['players'][pl]['hands']
    tot=[0]*len(acts); w=0
    for h in hs:
        if h.get('strategy') and h['reach']>0:
            w+=h['reach']
            for i,f in enumerate(h['strategy']): tot[i]+=h['reach']*f
    return r['positions'][pl], {a:round(x/w,3) for a,x in zip(acts,tot)}
A=lambda i:{"type":"action","index":i}
out=[freq(post('node',{"path":p})) for p in [[],[A(0)],[A(0),A(0)]]]
print(tag,round(time.time()-t),'s','iter',st.get('iteration'),'expl%',st.get('exploit_pct'),out,flush=True)
