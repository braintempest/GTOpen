import json,urllib.request,time,sys
B='http://127.0.0.1:3737/api/'
def post(p,b=None):
    r=urllib.request.Request(B+p,data=json.dumps(b or {}).encode(),headers={'Content-Type':'application/json'})
    try: return json.load(urllib.request.urlopen(r,timeout=900))
    except urllib.error.HTTPError as e: print(p,e.read().decode()[:400]); raise
def get(p): return json.load(urllib.request.urlopen(B+p,timeout=600))
r,r3=json.load(open('/tmp/exports.json'))
sz=[{"bet":"50","raise":"","donk":""},{"bet":"75","raise":"","donk":""},{"bet":"75","raise":"","donk":""}]
res={}
for tag,sq in [x for x in [('chips',None),('squid',r['squid'])] if x[0]==sys.argv[2]]:
    req={"board":"Kh7d2c","range_oop":r['range_oop'],"range_ip":r['range_ip'],"starting_pot":r['pot_bb'],"effective_stack":r['eff_stack_bb'],
         "rake_pct":r['rake_pct'],"rake_cap":r['rake_cap'],"allin_threshold":85,"add_allin":True,"max_raises":1,"oop":sz,"ip":sz}
    if sq: req['squid']=sq
    info=post('spot',req); t=time.time()
    post("solve",{"max_iterations":int(sys.argv[1]),"target_exploit_pct":1.0})
    time.sleep(2)
    while get('status').get('state')=='running': time.sleep(2)
    st=get('status')
    root=post('node',{"path":[]})
    # BB checks; then BTN node
    ip=post('node',{"path":[{"type":"action","index":0}]})
    def freq(n):
        acts=[a['label'] for a in n['actions']]; pl=n['player']; hs=n['players'][pl]['hands']
        tot=[0]*len(acts); w=0
        for h in hs:
            if h.get('strategy') and h['reach']>0:
                w+=h['reach']
                for i,f in enumerate(h['strategy']): tot[i]+=h['reach']*f
        return {a:round(t/w,3) for a,t in zip(acts,tot)}
    print(tag, round(time.time()-t),'s', 'iter',st.get('iteration'),'expl',st.get('exploitability'), 'root',freq(root),'BTN vs check',freq(ip),flush=True)
