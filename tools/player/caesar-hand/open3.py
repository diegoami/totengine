exec(open('open.py').read()); exec(open('pos.py').read()); DEAR=200; RESERVE=0; KEEPGOLD=0
KEEP.clear(); KEEP.update({VS:6,B:8,GV:5,NB:3,MS:3,GN:3,MD:2,AQ:2,AS:4,BX:4,NM:4,NV:5,SM:4,BR:4,PI:4,JB:3,AU:3,AC:3,CE:3,CD:3,DR:4,NN:4,LM:4,ST:3,BG:4,SO:4,TR:4,LP:4,AD:6})
def early3():
    p.blocked=set(); p.administer(); p.recruit(keep=0)
    N=p.host('N')
    p.hunt(least=.8,sure=.95,among=N['men'],leash=[GV]); 
    free={u['index'] for u in p.units if p.crow(p.at(u),B)<=10}-N['men']-ids('Centurion','Detach','Citizens','Plunder','Gallic Town')
    p.hunt(least=.8,sure=.95,among=free,leash=[B]); p.home([B],free)
    train=ids('Plunder','Detach','Onager','Scorpio','Siege')-free
    close={i for i in train if p.crow(p.at(p.unit(i)),GV)<=6}
    p.home([GV],N['men']|close); p.home([GV],train-close)
    p.loot(); p.purse(keep=200,dear=60)
def declare(owner,ids_):
    "the first blow, at whoever of them stands nearest in the open"
    if owner not in p.peaceful(): return True
    p.eyes(); c=[]
    for q,l in p._stacks.items():
        if l[0]['owner']!=owner or q in p._hers: continue
        for i in ids_:
            u=p.unit(i)
            if not u or p.worth(u)<100 or u['hp']<24: continue
            f,b=p.reach(u); s=min((r for r in p.around(q) if r in f and u['moves_left']-f[r]>=p.parts),key=lambda r:f[r],default=None)
            if s: c.append((-p.worst(u,q,u['moves_left']-f[s]),f[s],i,q,s,b))
    if not c: return False
    o,_,i,q,s,b=min(c,key=lambda x:x[:2]); u=p.unit(i)
    if s!=p.at(u): u=p.walk(u,p.path(b,p.at(u),s))
    if u and p.at(u)==s: r=p.act('move',unit=i,to=list(q),sure=True); p.look(); print('  war on',owner,q,r.get('outcome') or r.get('error'))
    return owner not in p.peaceful()
BEL=[AS,BX,NV,NM,SM,PI,BR]
def reload(t):
    f=os.path.abspath('sv/%s_%d'%(p.start['seed'],t)); print(p.act('load',file=f).get('ok')); d=json.load(open(f+'.orders'))
    p.orders=d['orders']; p.over=None; p.messages=[]; p.said=[]; p.blocked=set()
    p.__dict__['_hosts']={k:{**v,'men':set(v['men']),'goals':[tuple(g) for g in v['goals']],'base':tuple(v['base']) if v.get('base') else None} for k,v in d['hosts'].items()}
    p.look()
