exec(open('g7a.py').read()); ARMIES=ARMIES+('J','K','C','P'); K=p.host('K'); C=p.host('C'); P=p.host('P'); J=p.host('J'); w={B:3,NM:3,SM:1,JB:2,AU:1,LM:1}; FEED=((BX,AS),(SM,NM))
SB=[(62,84),(64,84),(66,84),(66,86),(67,87),(68,88),(68,90),(68,92),(66,92),(64,92),(62,92),(61,91),(60,90)]
S=[LM,(74,66),(72,66),(70,66),(68,66),(65,67),(63,67),ST,(62,70),(62,72),(62,74),(62,76),(62,78),(61,79),(61,81),(62,82),(64,84),(66,84),(66,86),(67,87),(68,88),(68,90)]
def swipe(h,least=.8):
    "the men of an army beat what stands within two squares, then close up"
    i=[i for i in h['men'] if p.unit(i)]; 
    if not i: return
    s=Counter(p.at(p.unit(x)) for x in i).most_common(1)[0][0]; p.blocked=set(); p.eyes()
    p.hunt(least,.95,among={x for x in i if p.worth(p.unit(x))<100},targets=[q for q in p._war if p.crow(q,s)<=2 and q not in p._hers and not any(y['name'] in('Outpost','Oppidum') for y in p._stacks[q])],rounds=10); p.eyes()
SS=[(60,90),(58,92),(58,94),(58,96),(58,98),(58,100),(58,102),(58,104)]
def look():
    s=Counter(p.at(p.unit(i)) for i in P['men'] if p.unit(i)).most_common(1)
    if s: p.eyes(); print(p.map(*s[0][0],6)); print(p.foes(*s[0][0],4)); print('  P',s,[(p.at(c),c['name'],c.get('owner')) for c in p.state['seen_cities']],[(p.unit(i)['name'][:5],p.unit(i)['hp']) for i in P['men'] if p.unit(i) and p.worth(p.unit(i))>=100])
