exec(open('open3.py').read())
CALM=6
def strike_day(h,goal,least=.55):
    "drive there and storm on the same day; the rest of the day everybody goes in"
    men=h['men']; s=p.drive(men,goal); p.eyes()
    done=p.storm(goal,least,.88,men)
    if not done and p.ready(men,goal)>=3:
        p.hunt(.7,.93,among=men,targets=[q for q in p._war if p.crow(q,goal)<=3 and q not in p._hers],rounds=30); p.drive(men,goal); done=p.storm(goal,least,.88,men)
    if done:
        p.say(f"  *** TAKEN {goal} in turn {p.state['turn']}"); h['base']=goal; p.eyes()
        p.home([goal],{i for i in men if p.unit(i)})
    return done
def leave(h,q,n):
    "the most wounded stay as the garrison"
    c=sorted((p.unit(i) for i in h['men'] if p.unit(i) and p.at(p.unit(i))==q and p.unit(i)['name'] in war.FODDER and 'Cavalry' not in p.unit(i)['name']),key=lambda u:(u['hp'],-p.kind(u)['defense']))
    for u in c[:n]: h['men'].discard(u['index'])
def campaign_day(name,least=.55,need=12,rest=False):
    h=p.host(name)
    while h['goals'] and p.city_at(h['goals'][0]): h['goals'].pop(0)
    base=h.get('base')
    men=h['men']
    if not men: return
    fresh=[i for i in men if p.kind(p.unit(i))['attack'] and p.unit(i)['hp']>=.6*p.unit(i)['hp_most']]
    if h['goals'] and not rest and len(fresh)>=need and (not base or not p.city_at(base) or calm(base)<=CALM):
        g=h['goals'][0]
        if base and p.city_at(base) and not h.get('left')==base: leave(h,base,KEEP.get(base,4)); h['left']=base; men=h['men']
        weak={i for i in men if p.kind(p.unit(i))['attack'] and p.unit(i)['hp']<.45*p.unit(i)['hp_most']} if base and p.city_at(base) else set()
        go={'men':men-weak,'goals':h['goals'],'base':base}
        if strike_day(go,g,least):
            h['base']=g; h['goals'].pop(0); p.hunt(.85,.96,among=men,leash=[g]); p.home([g],{i for i in men if p.unit(i)}); 
            for i in weak: 
                if p.unit(i): p.toward(p.unit(i),g)
            return True
        h['base']=None if not(base and p.city_at(base)) else base
        p.camp(go['men'])
        return False
    if base and p.city_at(base):
        p.hunt(.8,.95,among=men,leash=[base]); p.home([base],{i for i in men if p.unit(i)})
def D(n=1,hosts=('A',),before=None,rest=False,need=12,save=True):
    for _ in range(n):
        if p.over: break
        t=p.state['turn']; had={p.at(c) for c in p.cities}; p.blocked=set()
        p.administer(); p.recruit(keep=KEEPGOLD)
        for x in hosts: campaign_day(x,rest=rest,need=need)
        if before: before()
        spread(); BB[:]=[b for b in dict.fromkeys(BB+[h['base'] for h in p.hosts().values() if h.get('base')]) if p.city_at(b)]
        p.standard(BB,rest_free(),dear=DEAR,keep=RESERVE)
        out=compact(p.day()); print(brief(out))
        lost=had-{p.at(c) for c in p.cities}
        if lost: print('  LOST CITIES',lost)
        if save:
            f=os.path.abspath('sv/%s_%d'%(p.start['seed'],p.state['turn'])); p.act('save',file=f); json.dump({**p.start,'orders':p.orders,'hosts':{k:{**v,'men':sorted(v['men'])} for k,v in p.hosts().items()},'keep':[]},open(f+'.orders','w'))
def supply(dst,name=None,least=6):
    "what Bibracte has to spare goes up the road in one body, the same day"
    g=p.guards(2,KEEP); mine=set().union(*[h['men'] for h in p.hosts().values()]) if p.hosts() else set()
    c=[u['index'] for u in p.here(B,0) if u['name'] in('Aedui Auxilia','Roman Auxilia') and u['index'] not in g and u['index'] not in mine and u['moves_left']>=8*0.9]
    if len(c)>=least:
        p.drive(set(c),dst); p.home([dst],set(c)); n=0
        for i in c:
            if p.unit(i) and p.at(p.unit(i))==dst and name: p.host(name)['men'].add(i); n+=1
        p.say(f'  supply {len(c)} -> {dst}')
def calm(q,r=3): return foes_near(q,r)
def to_B():
    p.eyes(); A=p.host('A'); A['base']=B
    for i in sorted(A['men'],key=lambda i:-p.kind(p.unit(i))['defense'] if p.unit(i) else 0):
        if p.unit(i) and p.at(p.unit(i))!=B: p.toward(p.unit(i),B)
def escort(name,goal):
    "a group with precious people keeps to one square"
    h=p.host(name); h['men']={i for i in h['men'] if p.unit(i)}
    if not h['men'] or all(p.at(p.unit(i))==goal for i in h['men']): return
    us=[p.unit(i) for i in h['men']]; p.eyes()
    fs=[p.reach(u)[0] for u in us]; f=p.reach({**us[0],'type':66},10**6,goal)[0]
    can=[q for q in fs[0] if all(q in g for g in fs) and q in f]
    if can:
        q=min(can,key=lambda q:f[q]); 
        for u in sorted(us,key=lambda u:-p.kind(u)['defense']): p.toward(p.unit(u['index']),q)
        print('  escort at',q,round(f[q]/p.parts,1),'to go')
    for i in h['men']: 
        if p.unit(i): p.fortify(p.unit(i))
CALM=40
def bfs():
    if p.city_at(AS): supply(AS,'R')
def bring(src,dst,name,least=6,keep=None,also=()):
    "the surplus of src goes to dst in one body and joins the host there"
    g=p.guards(2,KEEP); mine=set().union(*[h['men'] for h in p.hosts().values()])
    c={u['index'] for u in p.here(src,0) if (u['name'] in war.FODDER or u['name'] in also) and u['index'] not in g and u['index'] not in mine and u['moves_left']>=p.parts*3}
    k='way_%s'%name; on=p.hosts().setdefault(k,{'men':set(),'goals':[]}); on['men']={i for i in on['men'] if p.unit(i)}
    if len(c)>=least: on['men']|=c
    if on['men']:
        p.drive(on['men'],dst)
        if p.city_at(dst): p.home([dst],set(on['men']))
        for i in list(on['men']):
            if p.unit(i) and p.crow(p.at(p.unit(i)),dst)<=(0 if p.city_at(dst) else 1): on['men'].discard(i); p.host(name)['men'].add(i)
def camp_day(name):
    h=p.host(name); 
    if not h['men']: return
    q=max({p.at(p.unit(i)) for i in h['men']},key=lambda q:len(p.here(q))); p.hunt(.85,.97,among=h['men'],leash=[q]); p.home([q],{i for i in h['men'] if p.unit(i)})
def declare_at(q,men):
    "the town itself is at peace with us: a cheap man brings the declaration"
    p.eyes()
    if q in p._war or q not in p._stacks: return
    for i in sorted(men,key=lambda i:p.worth(p.unit(i)) if p.unit(i) else 9999):
        u=p.unit(i)
        if not u or u['name'] not in war.FODDER: continue
        f,b=p.reach(u); s=min((r for r in p.around(q) if r in f and u['moves_left']-f[r]>=p.parts),key=lambda r:f[r],default=None)
        if not s: continue
        if s!=p.at(u): u=p.walk(u,p.path(b,p.at(u),s))
        if u and p.at(u)==s:
            r=p.act('move',unit=i,to=list(q),sure=True); p.look(); p.eyes(); print('  war at',q,r.get('outcome') or r.get('error')); return
_storm=type(p).storm
def storm2(self,q,least=.55,sure=.9,among=None,guns=True):
    self.eyes()
    if q not in self._stacks: self.peek(q,among); self.eyes()
    if q in self._stacks and q not in self._war: declare_at(q,among or [u['index'] for u in self.units])
    return _storm(self,q,least,sure,among,guns)
p.storm=storm2.__get__(p)
