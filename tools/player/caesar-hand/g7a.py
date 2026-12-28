exec(open('g5b.py').read())
def gather_home():
    "until spring: Centurions by air, everybody else into Bibracte"
    for u in list(p.units):
        if p.kind(u)['domain']==0 and p.at(u)!=B and p.unit(u['index']) and (u['name'].startswith(LEG) or u['name'].startswith('Titus') or u['name'] in('Cretan Archers','Balearic Slingers','Detachment')) and u['moves_left']>0: p.toward(u,B)
    fly(['Centurion'],GV,B); p.recruit(keep=0)
def legions_in(t=B):
    p.blocked=set(); g={u['index'] for u in p.units if (u['name'].startswith(LEG) or u['name'].startswith('Titus') or u['name']=='Detachment') and not p.city_at(p.at(u)) and p.crow(p.at(u),t)<22}
    for i in sorted(g,key=lambda i:p.crow(p.at(p.unit(i)),t)): 
        if p.unit(i): p.toward(p.unit(i),t)
    print('  legions',[(p.unit(i)['name'][:5],p.unit(i)['hp'],p.at(p.unit(i))) for i in ids(*LEG,'Titus')])
def clean(q,least=.8,sure=.93,names_=None):
    "the garrison beats what stands around and comes home"
    p.blocked=set(); p.eyes(); g={u['index'] for u in p.here(q,0) if p.kind(u)['attack'] and p.worth(u)<100}; n=len(p.said)
    p.hunt(least,sure,among=g,leash=[q]); p.home([q],{i for i in g if p.unit(i)}); print('  clean',q,p.said[n:][-2:],len(p.here(q,0)))
def together(src,dst,leghp=24,most=99):
    "the surplus and the legions of one town go to the next as one body"
    p.blocked=set(); H=p.host('H'); H['men']=set(); fill(H,src,most); H['men']|={i for i in ids(*LEG,'Titus') if p.at(p.unit(i))==src and p.unit(i)['hp']>=leghp}
    n=len(H['men']); p.drive(H['men'],dst); p.home([dst],{i for i in H['men'] if p.unit(i)}); print('  together',src,dst,n,dict(Counter(p.at(p.unit(i)) for i in H['men'] if p.unit(i)))); H['men']=set()
def season(n,want,feed=((AS,BX),),after=None,stop=None):
    for _ in range(n):
        had=len(p.cities); turn(want,chain=((B,AS),))
        for q in [p.at(c) for c in p.cities if p.at(c)[1]<72 and len(p.here(p.at(c),0))>5]: clean(q) if foes_near(q,2) else 0
        together(B,AS)
        for a,b in feed: 
            if p.city_at(a) and p.city_at(b): together(a,b,99)
        p.recruit(keep=0)
        if after: after()
        if len(p.cities)<had: print('!!! LOST A TOWN'); break
    names(); print([(p.unit(i)['name'][:5],p.unit(i)['hp'],p.at(p.unit(i))) for i in ids(*LEG,'Titus','Centurion')],p.state['date'])
def day(armies,want,feed=(),after=None,also=()):
    "armies: list of (host name, goal); one day of all of them, the towns and the recruits"
    res={}
    for n,g in armies:
        h=p.host(n); h['men']={i for i in h['men'] if p.unit(i)}
        if not h['men'] or p.city_at(g): continue
        ok=advance(h,g); res[n]=ok
        if ok:
            for i in h['men']:
                if p.unit(i) and p.at(p.unit(i))!=g: p.toward(p.unit(i),g)
            h['men']=set()
    had=len(p.cities); turn(want,chain=((B,AS),)+tuple(also))
    for q in [p.at(c) for c in p.cities if p.at(c)[1]<72 and len(p.here(p.at(c),0))>5]:
        if foes_near(q,2): clean(q)
    together(B,AS)
    for a,b in feed:
        if p.city_at(a) and p.city_at(b): together(a,b,99)
    p.recruit(keep=0)
    if after: after()
    if len(p.cities)<had: print('!!! LOST A TOWN')
    for n,g in armies: print('  army',n,g,dict(Counter(p.at(p.unit(i)) for i in p.host(n)['men'] if p.unit(i))))
    return res
def army(name,src,legs_,most=99):
    h=p.host(name); h['men']=set(); fill(h,src,most); L_=sorted((i for i in ids(*LEG,'Titus') if p.at(p.unit(i))==src and p.unit(i)['hp']>=30 and i not in field()),key=lambda i:-p.unit(i)['hp'])[:legs_]; h['men']|=set(L_); print('  army',name,len(h['men']),'legions',len(L_))
def legs_list(): print([(p.unit(i)['name'][:5],p.unit(i)['hp'],p.at(p.unit(i))) for i in ids(*LEG,'Titus','Marc','Centurion')],p.state['date'])
def mint(q,most=1600):
    "plunder in a town and some money make a Centurion there"
    c=p.city_at(q); pl=[u for u in p.here(q,0) if u['name']=='Plunder']
    if not c or c.get('disorder'): return
    p.act('build',city=c['index'],unit_type=46); p.look()
    for u in pl:
        c=p.city_at(q)
        if c['shield_box']<600: p.act('disband',unit=u['index']); p.look()
    c=p.city_at(q); print('  mint',c['name'],c['shield_box'],c['building'].get('name'),c['price'])
    if c['price'] and c['price']<=most: print(p.act('buy',city=c['index']).get('ok')); p.look()
def finish(goal,ids_,lead=.8,last=.55):
    "one after another: leaders where they are sure, cheap men where not"
    p.blocked=set()
    inside=lambda:[(f['name'][:9],f['hp']) for f in p._stacks.get(goal,[])]
    for _ in range(60):
        p.look(); p.eyes()
        if goal not in p._stacks: break
        o=sorted(((round(p.worst(p.unit(i),goal),2),p.unit(i)['name'][:5],p.unit(i)['hp'],p.unit(i)['moves_left'],i) for i in ids_ if p.unit(i) and p.kind(p.unit(i))['attack'] and p.unit(i)['moves_left']>=p.parts and p.at(p.unit(i)) in p.around(goal)),reverse=True)
        if not o: print('  nobody left',inside()); return False
        cheap=[x for x in o if p.worth(p.unit(x[4]))<100]
        pick=o[0] if o[0][0]>=lead else (max(cheap,key=lambda x:(x[0],x[2])) if cheap else o[0] if o[0][0]>=last else None)
        if not pick: print('  stop',o[:3],inside()); return False
        r=p.act('move',unit=pick[4],to=list(goal)); print('  ',pick[:3],r.get('outcome') or r.get('error'))
        if not r.get('ok'): p.look(); ids_=set(ids_)-{pick[4]}
    p.enter(goal,ids_); p.look()
    for i in ids_:
        if p.unit(i) and p.at(p.unit(i))!=goal and p.city_at(goal): p.toward(p.unit(i),goal)
    return bool(p.city_at(goal))
def leg_go(src,dst,k=9):
    g={i for i in sorted(ids(*LEG),key=lambda i:-p.unit(i)['hp']) if p.at(p.unit(i))==src and i not in field()}; g=set(list(g)[:k])
    if g: p.blocked=set(); p.drive(g,dst); p.home([dst],g); print('  legions to',dst,[(p.unit(i)['name'][:5],p.at(p.unit(i))) for i in g if p.unit(i)])
def way(h,points):
    "legions first along the given squares as far as their legs go, real zones of control heeded; the men close up"
    p.blocked=set(); h['men']={i for i in h['men'] if p.unit(i)}
    L_=[i for i in h['men'] if p.worth(p.unit(i))>=100 and p.unit(i)['hp']>=16]
    if not L_: print('  way: no legion'); return None
    m=Counter(p.at(p.unit(i)) for i in L_).most_common(1)[0][0]; k=min(range(len(points)),key=lambda j:(p.crow(points[j],m),-j)); points=points[k:]
    for q in points:
        for i in L_:
            u=p.unit(i)
            if u and p.at(u)!=q and u['moves_left']>0:
                p.eyes(); f,b=p.reach(u,10**6)
                if q in f: p.walk(u,p.path(b,p.at(u),q))
        if not all(p.unit(i) and p.at(p.unit(i))==q for i in L_): break
    s=Counter(p.at(p.unit(i)) for i in L_ if p.unit(i)).most_common(1)[0][0]
    for i in h['men']:
        if p.unit(i) and p.at(p.unit(i))!=s: p.toward(p.unit(i),s)
    print('  way',s,dict(Counter((p.at(p.unit(i)),p.unit(i)['name'][:3]) for i in h['men'] if p.unit(i))),[(p.unit(i)['hp'],p.unit(i)['moves_left']) for i in L_ if p.unit(i)]); return s
def north():
    for i in ids("I '","V '","VI '","XV '",'Marc'):
        u=p.unit(i)
        if p.at(u)[1]>72 and u['moves_left']>0: p.blocked=set(); p.toward(u,B)
def day2(armies,want,feed,after=None):
    "as day(), but the armies march with way(): legions first along the cheapest free road; storm when within a day"
    for n,g in armies:
        h=p.host(n); h['men']={i for i in h['men'] if p.unit(i)}
        if not h['men'] or p.city_at(g): continue
        s=Counter(p.at(p.unit(i)) for i in h['men']).most_common(1)[0][0]; p.blocked=set(); p.eyes()
        p.hunt(.8,.95,among={i for i in h['men'] if p.worth(p.unit(i))<100},targets=[q for q in p._war if p.crow(q,s)<=2 and q not in p._hers and not any(x['name'] in('Outpost','Oppidum') for x in p._stacks[q])],rounds=8); p.eyes()
        v=sorted((p.unit(i) for i in h['men'] if p.unit(i) and p.at(p.unit(i))==s and p.worth(p.unit(i))<100),key=lambda u:-u['moves_left']); v=v[len(v)//3] if v else None
        if not v: continue
        p.unknown=16; f,b=p.reach(v,10**6); p.unknown=48; c=[q for q in p.around(g) if q in f]
        if not c: print('  no free way',s,g); advance(h,g); continue
        q=min(c,key=lambda q:f[q]); print('  day2',p.state['turn'],n,s,'->',g,f[q],'of',v['moves_left'],len(h['men']))
        if f[q]<=v['moves_left']-p.parts:
            ok=go(g,h)
            if not ok: ok=finish(g,{i for i in h['men'] if p.unit(i)}) if len([1 for i in h['men'] if p.unit(i) and p.at(p.unit(i)) in p.around(g)])>=4 else False
            if ok:
                for i in h['men']:
                    if p.unit(i): p.toward(p.unit(i),g)
                h['men']=set(); print('   *** ',g,p.points()); continue
        pts=p.path(b,s,q); stop=[r for r in pts if p.crow(r,g)>=(1 if p.parts==8 and f[q]<=v['moves_left'] else 3)]
        L_=[i for i in h['men'] if p.unit(i) and p.worth(p.unit(i))>=100]
        if stop and L_: way(h,stop)
    had=len(p.cities); turn(want,chain=((B,AS),))
    for q in [p.at(c) for c in p.cities if p.at(c)[1]<75 and len(p.here(p.at(c),0))>5]:
        if foes_near(q,2): clean(q)
    together(B,AS)
    for a,b in feed:
        if p.city_at(a) and p.city_at(b): together(a,b)
    p.recruit(keep=0); north()
    if after: after()
    if len(p.cities)<had: print('!!! LOST A TOWN')
    names(); print('  ',{n:dict(Counter(p.at(p.unit(i)) for i in p.host(n)['men'] if p.unit(i))) for n,g in armies})
def legion_day(name,goal,least=.9):
    "legions alone: march by day, storm when all odds are good"
    h=p.host(name); h['men']={i for i in h['men'] if p.unit(i)}; L_=set(h['men'])
    if not L_ or p.city_at(goal): return bool(p.city_at(goal))
    p.blocked=set(); s=p.drive(L_,goal); p.eyes(); print('  legions',goal,[(p.unit(i)['name'][:5],p.unit(i)['hp'],p.unit(i)['moves_left'],p.at(p.unit(i)),round(p.worst(p.unit(i),goal),2)) for i in L_ if p.unit(i)],[(x['name'][:8],x['hp']) for x in p._stacks.get(goal,[])])
    if any(p.unit(i) and p.at(p.unit(i)) in p.around(goal) for i in L_):
        if finish(goal,L_,lead=least,last=least): h['men']=set(); print('   *** ',goal,p.points()); return True
    return False
def send(pre,t):
    for i in ids(pre):
        p.blocked=set(); u=p.unit(i)
        if p.at(u)!=t: p.toward(u,t); print('  send',pre,p.at(p.unit(i)) if p.unit(i) else None)
def ambiorix():
    p.look(); p.eyes(); a=[(q,f['hp']) for q,l in p._stacks.items() for f in l if f['name']=='Ambiorix']; print('  Ambiorix',a)
    for q,hp in a:
        for _ in range(20):
            if q not in p._stacks or not any(x['name']=='Ambiorix' for x in p._stacks[q]): print('  *** he is gone'); return True
            c=[]
            for u in p.units:
                if p.kind(u)['attack'] and p.crow(p.at(u),q)<=8 and u['moves_left']>0 and u['name']!='Julius Caesar':
                    r,b=p.reach(u); s=min((x for x in p.around(q) if x in r and u['moves_left']-r[x]>0),key=lambda x:r[x],default=None)
                    if s:
                        o=p.worst(u,q,u['moves_left']-r[s]); leg=p.worth(u)>=100
                        if leg and o<.7: continue
                        c.append((0 if o>=.7 else 1,-round(o,1),-u['hp'],r[s],u['index'],s,b))
            if not c: print('  out of reach'); return False
            x=min(c,key=lambda x:x[:5]); u=p.unit(x[4])
            if x[5]!=p.at(u): u=p.walk(u,p.path(x[6],p.at(u),x[5]))
            if u and p.at(u)==x[5]: r=p.act('move',unit=x[4],to=list(q)); print('   ',u['name'],-x[1],r.get('outcome') or r.get('error'))
            p.look(); p.eyes()
def move_all(ids_,t):
    p.blocked=set()
    for i in list(ids_):
        if p.unit(i) and p.at(p.unit(i))!=t: p.toward(p.unit(i),t)
    print('  at',t,sum(1 for i in ids_ if p.unit(i) and p.at(p.unit(i))==t),'of',len(ids_),dict(Counter(p.at(p.unit(i)) for i in ids_ if p.unit(i)).most_common(4)))
exec("def declare_at"+open('blitz.py').read().split('def declare_at')[1].split('_storm=')[0])
