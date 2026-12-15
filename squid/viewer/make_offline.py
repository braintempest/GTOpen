import json,os,sys
d='/home/user/viewer/'; s=open(d+'index.html').read()
idx=json.load(open(d+'data/index.json'))
st={b:json.load(open(d+f'data/{b}.json')) for b in idx['states']}
a="  if(!index){try{index=await (await fetch('data/index.json')).json()}catch(e){index={states:{}}}}"
b="  if(!cache[b]){try{cache[b]=await (await fetch('data/'+b+'.json')).json()}catch(e){$('ttl').textContent='Could not load this state';return}}"
assert a in s and b in s
s=s.replace(a,"  if(!index)index=EMBED.index;").replace(b,"  if(!cache[b])cache[b]=EMBED.states[b];")
i=s.index('<script>\n',s.index('</section>'))+len('<script>\n')
s=s[:i]+'const EMBED='+json.dumps({"index":idx,"states":st},separators=(',',':'))+';\n'+s[i:]
open(sys.argv[1],'w').write(s); print(len(s))
