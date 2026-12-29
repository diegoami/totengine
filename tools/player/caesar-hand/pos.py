NM=(144,38); NV=(164,32); BR=(125,43); SM=(129,37); PI=(129,27); KEEP.update({B:8,GV:5,AS:4,BX:5,NM:5,NV:6,BR:4,SM:5,PI:4}); setup(); RESERVE=0
def st(x,y,r=8): print(p.men(x,y,r)[:3000]); print(p.foes(x,y,r)); print(len(p.here(B,0)),{k:len(v['men']) for k,v in p.hosts().items()})
JB=(96,38); AU=(85,39); AC=(74,48); CE=(73,57); CD=(48,48); DR=(43,53); NN=(59,61); GS=(21,41); LM=(75,69); ST=(63,69); BG=(60,88); SO=(58,106); TR=(73,109); LP=(38,104)
KEEP.update({VS:6,JB:3,AU:3,AC:3,CE:3,CD:3,DR:4,NN:4,LM:4,ST:3,BG:4,SO:4,TR:4,LP:4})
def cents(): pass
def head():
    for k in [k for k,h in p.hosts().items() if not {i for i in h["men"] if p.unit(i)}]: p.hosts().pop(k)
    for n,h in p.hosts().items():
        if h['men']:
            at={}
            for i in h['men']:
                u=p.unit(i)
                if not u: continue
                at.setdefault(p.at(u),[]).append(u)
            q=max(at,key=lambda q:len(at[q])); L=[u for u in at[q] if p.worth(u)>=100]
            print(' host',n,len(h['men']),'at',q,len(at[q]),'legions',[(u['name'][:6],u['hp']) for u in L],'->',h['goals'][:2],'near:',p.foes(q[0],q[1],3).replace('\n','; ')[:300])
def onager(q,most=4500):
    "step by step: buy the dearer thing next in size, then name a dearer one, so that nothing is finished before its time"
    c=p.city_at(q); chain=[(66,80),(28,0),(1,300),(71,450)]
    if not c or 71 not in c['can_build']['units']: return
    box=c['shield_box']; g=p.state['civ']['gold']
    steps=[(66,80),(1,300),(71,450)]
    for kind,need in steps:
        if box<need:
            p.act('build',city=c['index'],unit_type=kind); p.look(); c=p.city_at(q)
            if c['price'] and c['price']<=min(most,g-600):
                r=p.act('buy',city=c['index']); p.look()
            break
    p.act('build',city=c['index'],unit_type=71)
def onager(q):
    c=p.city_at(q); st=[u for u in p.here(q,0) if u['name']=='Plunder']
    if not c or not st or 71 not in c['can_build']['units']: return
    p.act('build',city=c['index'],unit_type=71); p.look()
    n=len(st); g=p.state['civ']['gold']
    for u in st[:(1 if g>6000 and n<4 else 2)]: p.act('disband',unit=u['index']); p.look()
    c=p.city_at(q)
    if c['price'] and c['price']<g-800: print('onager bought',p.act('buy',city=c['index']).get('ok'),c['price'])
AD=(181,31); KEEP[AD]=6
def together(ids,q):
    "everybody to the square q, shields first"
    p.eyes()
    for i in sorted([i for i in ids if p.unit(i)],key=lambda i:-p.kind(p.unit(i))['defense']*p.unit(i)['hp']):
        if p.unit(i) and p.at(p.unit(i))!=q: p.toward(p.unit(i),q)
    return [p.at(p.unit(i))==q for i in ids if p.unit(i)].count(True),len([i for i in ids if p.unit(i)])
def S_day(cands):
    S=p.host('S'); S['hold']=True; p.eyes()
    main=max((p.at(p.unit(i)) for i in S['men'] if p.unit(i)),key=lambda q:len(p.here(q)))
    if p.terrain(main)==2 or p.terrain(main)==14:
        site=main
    else:
        site=next((q for q in cands if p.terrain(q) in(2,14) and q not in p._foes),None)
        if not site: print('no site',[(q,p.terrain(q)) for q in cands]); return
    print('  site',site,p.ground(site)['name'],together(S['men'],site))
    for i in ids('Detach')&S['men']:
        u=p.unit(i)
        if p.at(u)==site and p.terrain(site)==2 and u['moves_left']>0: print('  works',p.act('irrigation',unit=i).get('error') or 'ok')
    if p.terrain(site)==14: 
        p.look(); print('  shoot',p.shoot([AD],S['men'])); p.look(); p.eyes(); print('  ',[(f['name'],f['hp'],f['veteran']) for f in p._stacks.get(AD,[])])
def allow(name,q,n):
    "n men of a host stay in q for good"
