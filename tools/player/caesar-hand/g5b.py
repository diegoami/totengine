exec(open('blitz.py').read()); exec(open('pos.py').read()); 
KEEP.update({AS:9,NM:7,SM:6,B:7,NV:8,AD:8,GV:5}); KEEPGOLD=0
BB=[q for q in [B,GV,AS,NM,SM,BR,PI,BX,JB,AU,AC,CE,VS,NV,LM,CD,DR,NN,ST,BG,SO,TR,LP,AD] if p.city_at(q)]
A=p.host('A')
FOD=war.FODDER
ARMIES=('W','G','H','L')
def field(): return set().union(*[h['men'] for k,h in p.hosts().items() if k in ARMIES],set())
def names(): print({c['name'][:7]:len(p.here(p.at(c),0)) for c in p.cities},p.state['civ']['gold'],'points',p.points())
def go(goal,h,least=.55):
    p.blocked=set(); n=len(p.said); ok=strike_day({'men':{i for i in h['men'] if p.unit(i)},'goals':[goal],'base':None},goal,least)
    print(goal,ok); print('\n'.join(x for x in p.said[n:] if 'on to' not in x)); 
    if ok:
        h['base']=goal; h['goals']=[g for g in h['goals'] if g!=goal]; c=p.city_at(goal)
        if c and not any(i['id']==32 for i in c['improvements']): p.act('build',city=c['index'],improvement=32); p.look()
    return ok
def fill(h,q,most=99,names_=None):
    g=p.guards(2,KEEP); mine=field(); n=0
    for u in p.here(q,0):
        if n<most and (u['name'] in (names_ or FOD) or u['name'].startswith('Aquitani')) and u['index'] not in g and u['index'] not in mine: h['men'].add(u['index']); n+=1
    return n
def cent_hop(path,want):
    "recruiters go from town to town, a night inside each; want: how many stay where"
    for i in sorted(ids('Centurion')):
        u=p.unit(i); q=p.at(u); here=sum(1 for j in ids('Centurion') if p.at(p.unit(j))==q)
        if q not in path or here<=want.get(q,0): continue
        f,b=p.reach(u); c=[s for s in path[path.index(q)+1:] if p.city_at(s) and s in f and f[s]<=u['moves_left'] and sum(1 for j in ids('Centurion') if p.at(p.unit(j))==s)<max(want.get(s,0),1)]
        if c: p.toward(u,c[-1]); print('  centurion',q,'->',p.unit(i) and p.at(p.unit(i)))
def closeup():
    "whoever is out in the open goes into the nearest town of ours he can reach"
    for u in list(p.units):
        q=p.at(u)
        if u['index'] in field() or p.at(u)[1]>71 or p.worth(u)>=100 or p.city_at(q) or u['moves_left']<=0 or p.kind(u)['domain'] or u['name']=='Massacre' or not p.unit(u['index']): continue
        f,b=p.reach(u); c=[t for t in {p.at(c) for c in p.cities} if t in f]
        if c: p.toward(u,min(c,key=lambda t:f[t]))
        else: p.toward(u,min({p.at(c) for c in p.cities},key=lambda t:p.crow(q,t)))
    print('  outside',[(u['name'],p.at(u),u['hp']) for u in p.units if not p.city_at(p.at(u)) and u['name']!='Massacre'][:14])
def supply_road(path,least=4):
    for a,b in reversed(list(zip(path,path[1:]))):
        if p.city_at(a) and p.city_at(b): bring(a,b,'r%d_%d'%b,least)
    for a,b in zip(path,path[1:]):
        h=p.hosts().get('r%d_%d'%b)
        if h: h['men']={i for i in h['men'] if p.unit(i) and not p.city_at(p.at(p.unit(i)))}
def daily(roads=((B,AS),(NM,SM)),want={B:2,NM:2,SM:1}):
    p.blocked=set()
    for r in roads: supply_road(list(r),3)
    cent_hop([B,AS,NM,SM],want); closeup(); p.recruit(keep=0)
def fly(names_,src,dst):
    c=[u for u in p.here(src,0) if u['name'].startswith(tuple(names_))]
    if c and p.city_at(dst):
        r=p.act('airlift',unit=c[0]['index'],to_city=p.city_at(dst)['index'],sure=True); p.look(); print('  fly',c[0]['name'],src,'->',dst,r.get('outcome') or r.get('error')); return r.get('ok')

def march_up(chain=((B,AS),(AS,NV),(BX,NV))):
    p.blocked=set(); closeup()
    for a,b in reversed(chain): 
        if p.city_at(a) and p.city_at(b): bring(a,b,'m%d_%d'%b,3)
    for k,h in p.hosts().items():
        if k.startswith('m'): h['men']={i for i in h['men'] if p.unit(i) and not p.city_at(p.at(p.unit(i)))}
    for q in(BX,NV,AS): 
        g={u['index'] for u in p.here(q,0) if p.worth(u)<100}; p.hunt(.85,.96,among=g,leash=[q]); p.home([q],{i for i in g if p.unit(i)})
def camp_far(h,q):
    "march to q and stop there; whoever is on the way is beaten"
    p.blocked=set(); h['men']={i for i in h['men'] if p.unit(i)}
    if h['men']: r=p.drive(h['men'],q); from_=Counter(p.at(p.unit(i)) for i in h['men'] if p.unit(i)); print('  camp',r,dict(from_))
from collections import Counter
def turn(want,chain=((B,AS),(AS,NV),(BX,NV)),also=None):
    def f():
        p.blocked=set(); cent_hop([B,AS,NM,SM,BR,JB,AU,LM],want); p.recruit(keep=0); march_up(chain)
        if also: also()
    for k in [k for k in p.hosts() if k.startswith('way_r')]: p.hosts().pop(k)
    D(1,(),before=f); p.recruit(keep=0); names()

def bring(src,dst,name,least=6,keep=None,also=()):
    "the surplus of src goes to dst in one body; who is still on the road goes on"
    g=p.guards(2,KEEP); on=p.hosts().setdefault('way_'+name,{'men':set(),'goals':[]}); on['men']={i for i in on['men'] if p.unit(i) and not p.city_at(p.at(p.unit(i))) and i not in field()}
    c={u['index'] for u in p.here(src,0) if (u['name'] in FOD or u['name'].startswith('Aquitani') or u['name'] in also) and u['index'] not in g and u['index'] not in field() and u['moves_left']>=p.parts*3}
    if len(c)>=least: on['men']|=c
    if on['men']:
        p.drive(on['men'],dst)
        if p.city_at(dst): p.home([dst],{i for i in on['men'] if p.unit(i)})
def split_night(ids_,squares):
    us=sorted((p.unit(i) for i in ids_ if p.unit(i)),key=lambda u:-(p.kind(u)['defense']*u['hp']))
    for k,u in enumerate(us): p.toward(u,squares[k%len(squares)])
    print('  night at',dict(Counter(p.at(p.unit(i)) for i in ids_ if p.unit(i))))
def body(h,q,spread=True):
    "one body along the road, whoever bars it is beaten; at the end one step apart, if legs are left"
    p.blocked=set(); ids_={i for i in h['men'] if p.unit(i)}; s=p.drive(ids_,q); p.eyes()
    if s and spread and not p.city_at(s):
        near=[r for r in p.around(s) if r in p.squares and p.terrain(r)!=10 and r not in p._foes and not p.ground(r)['closed']]
        near=sorted(near,key=lambda r:p.crow(r,q))[-2:]
        us=[i for i in ids_ if p.at(p.unit(i))==s]
        for k,i in enumerate(us):
            if near and k%3 and p.unit(i)['moves_left']>0: p.walk(p.unit(i),[near[k%3-1]])
    print('  body',s,dict(Counter(p.at(p.unit(i)) for i in ids_ if p.unit(i))))
    return s
ORDER=[B,AS,NM,SM,BR,JB,AU,LM]
def legs(stop=None):
    for i in ids(*LEG):
        u=p.unit(i); q=p.at(u)
        if q not in ORDER or u['hp']<28 or i in field(): continue
        p.eyes(); f,b=p.reach(u)
        for t in reversed(ORDER[ORDER.index(q)+1:]):
            if p.city_at(t) and f.get(t,999)<=u['moves_left']: p.toward(u,t); print('  legion',q,'->',t); break
def with_legions(h,goal,steps=14):
    "the legions first, as far as they come on the way; the rest closes up on the square of the legions"
    p.blocked=set(); L_=[i for i in h['men'] if p.unit(i) and p.worth(p.unit(i))>=100]
    s=p.drive(set(L_),goal) if L_ else None
    q=Counter(p.at(p.unit(i)) for i in L_ if p.unit(i)).most_common(1)[0][0]
    for i in h['men']:
        if p.unit(i) and p.at(p.unit(i))!=q: p.toward(p.unit(i),q)
    for i in h['men']:
        if p.unit(i): p.fortify(p.unit(i))
    print('  with legions',q,dict(Counter(p.at(p.unit(i)) for i in h['men'] if p.unit(i))),'legions',[(p.unit(i)['name'][:5],p.unit(i)['hp'],p.at(p.unit(i))) for i in L_ if p.unit(i)])
    return q
def expedition(h,goal,days=1,**k):
    "days on the road with the legions; the storm as soon as the town is within a day"
    for _ in range(days):
        h['men']={i for i in h['men'] if p.unit(i)}
        if not h['men']: print('nobody left'); return False
        p.eyes(); main=Counter(p.at(p.unit(i)) for i in h['men']).most_common(1)[0][0]
        u=next(iter(sorted((p.unit(i) for i in h['men'] if p.at(p.unit(i))==main and p.unit(i)['name'] in FOD),key=lambda v:-v['moves_left'])[len(h['men'])//3:]),None)
        if u:
            p.unknown,p.ghost=16,True; f,b=p.reach(u,10**6); p.unknown,p.ghost=48,False; d=min((f[q] for q in p.around(goal) if q in f),default=None); print('  day',p.state['turn'],'main',main,'to go',d,'legs',u['moves_left'],'men',len(h['men']))
            if d is not None and d<=u['moves_left']-8:
                if go(goal,h): return True
        else: with_legions(h,goal); 
        if p.at(next(p.unit(i) for i in h['men'] if p.unit(i)))==main or True: with_legions(h,goal)
        turn(**k)
    return False
_rf=rest_free
def rest_free():
    s=_rf(); return {i for i in s if p.unit(i) and p.worth(p.unit(i))<100 and i not in field()}
def advance(h,goal):
    "one day of an expedition without the end of the day"
    h['men']={i for i in h['men'] if p.unit(i)}
    if not h['men']: print('nobody'); return False
    p.eyes(); main=Counter(p.at(p.unit(i)) for i in h['men']).most_common(1)[0][0]
    u=next(iter(sorted((p.unit(i) for i in h['men'] if p.at(p.unit(i))==main and p.unit(i)['name'] in FOD),key=lambda v:-v['moves_left'])[len(h['men'])//3:]),None); d=None
    if u:
        p.blocked=set(); p.unknown,p.ghost=16,True; f,b=p.reach(u,10**6); p.unknown,p.ghost=48,False; d=min((f[q] for q in p.around(goal) if q in f),default=None)
        print('  day',p.state['turn'],goal,'main',main,'to go',d,'legs',u['moves_left'],'men',len(h['men']))
        if d is not None and d<=u['moves_left']-8 and go(goal,h):
            for i in h['men']:
                if p.unit(i) and p.at(p.unit(i))!=goal: p.toward(p.unit(i),goal)
            return True
    if any(p.unit(i) and p.worth(p.unit(i))>=100 for i in h['men']): with_legions(h,goal)
    return False
