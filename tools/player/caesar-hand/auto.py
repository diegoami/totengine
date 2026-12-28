DEAR=330
RESERVE=3000
KEEPGOLD=300
exec(open('std.py').read())
import re
LOG=[]
def compact(text):
    out=[]; att={}
    for l in text.split('\n'):
        if any(k in l for k in ('unproteced','administration','join in the fight','loot a Helv','grew','built a unit','built Forced','Discovery')): continue
        m=re.search(r"attacked at (\d+,\d+): (beaten off|won), we lost (.*)",l)
        if m:
            a=att.setdefault(m[1],[0,[]]); 
            if m[2]=='won': a[1]+=re.findall(r'"([^"]+)"',m[3])
            else: a[0]+=1
            continue
        out.append(l)
    if att: out.insert(max(0,len(out)-1),'  night: '+'; '.join(f"{q}: {a[0]} beaten off"+(f", lost {', '.join(a[1])}" if a[1] else '') for q,a in att.items()))
    return '\n'.join(out)
def brief(out):
    keep=[]
    for l in out.split('\n'):
        if any(k in l for k in('TAKEN','LOST','== turn','took','destroyed','dies','slain','disbanded','revolt','Revolt','AMBUSH','no camp','no way','drive to','first blow','outpost','campaign ends','Victory')): keep.append(l[:150])
        m=re.search('night: (.*)',l)
        if m:
            lost=re.findall(r'(\d+,\d+): \d+ beaten off, lost ([^;]*)',m[1]); 
            if lost: keep.append('  night lost '+'; '.join(f"{a}: {len(b.split(', '))}" for a,b in lost))
    return '\n'.join(keep)
def foes_near(q,r): p.eyes(); return sum(len(l) for s,l in p._stacks.items() if s in p._war and s not in p._hers and p.crow(s,q)<=r)
def fit(ids): return [i for i in ids if p.unit(i) and p.kind(p.unit(i))['attack'] and p.unit(i)['hp']>=.6*p.unit(i)['hp_most']]
def act_host(name, strike=8, setout=14, calm=6, least=.55, sure=.9):
    h=p.host(name); base=h.get('base')
    while h['goals'] and p.city_at(h['goals'][0]): h['goals'].pop(0)
    if not h['men']: return
    stay=p.guards(2,KEEP); men=h['men']-stay if base else set(h['men'])
    goal=h['goals'][0] if h['goals'] else None
    if h.get('hold'): p.hunt(least=.85,sure=.96,among=men,leash=[max((p.at(p.unit(i)) for i in men),key=lambda q:len(p.here(q)))]); p.home([max((p.at(p.unit(i)) for i in men if p.unit(i)),key=lambda q:len(p.here(q)))],{i for i in men if p.unit(i)}); return
    if base and p.city_at(base): p.hunt(least=.8,sure=.95,among=men,leash=[base])
    men={i for i in men if p.unit(i)}
    if goal:
        c=p.foreign_city_at(goal)
        if c and c['owner'] in p.peaceful():
            if p.ready(men,goal)>=strike:
                p.peek(goal,men); q=p.quarry
                u=max((p.unit(i) for i in men if p.unit(i)),key=lambda u:p.worst(u,goal) if p.apart(p.at(u),goal)==1 and u['moves_left']>=8 and p.kind(u)['attack'] else -1)
                if p.apart(p.at(u),goal)==1: print('  war:',p.act('move',unit=u['index'],to=list(goal),sure=True).get('outcome')); p.look()
        if p.ready(men,goal)>=strike:
            done=p.storm(goal,least,sure,men)
            for _ in range(3):
                if done or any(p.apart(p.at(u),goal)==1 for u in p.units if u['index'] in men): break
                w,l=p.hunt(least=.75,sure=.93,among=men)
                done=p.storm(goal,least,sure,men)
                if not w: break
            if done:
                p.say(f'  *** TAKEN {goal} in turn {p.state["turn"]}'); h['base']=goal; KEEP.setdefault(goal,4); p.eyes()
                p.hunt(least=.85,sure=.95,among=men,leash=[goal])
                p.home([goal],men); h['goals'].pop(0)
                left=sorted((p.unit(i) for i in men if p.unit(i) and p.at(p.unit(i))==goal and p.unit(i)['name'] in war.FODDER),key=lambda u:(-p.kind(u)['defense'],u['hp']))
                for u in left[:KEEP[goal]]: h['men'].discard(u['index'])
                return True
            elif not base: p.drive(men,goal); return
        elif len(fit(men))>=setout and (not base or foes_near(base,4)<=calm):
            p.drive(men,goal); return
        elif not base:
            p.drive(men,goal); return
    if base and p.city_at(base): p.home([base],men)
def lift(src,dst,what):
    for u in p.here(src,0):
        if u['name']==what: return p.airlift(u['index'],dst)
def T(n=1, hosts=('A',), before=None, **k):
    for _ in range(n):
        if p.over: break
        p.blocked=set(); t=p.state['turn']; had={p.at(c) for c in p.cities}
        p.administer(); p.recruit(keep=KEEPGOLD)
        for h in hosts: act_host(h,**k); p.camp(p.host(h)['men'])
        a=p.host(hosts[0]); base=a.get('base')
        if base: feed(B,hosts[0],base)
        if before: before()
        spread()
        g=p.state['civ']['gold']
        p.standard(BB,rest_free(),dear=DEAR,keep=RESERVE)
        riot=sum(c['disorder'] for c in p.cities)
        out=compact(p.day()); print(brief(out))
        lost=had-{p.at(c) for c in p.cities}
        if lost: print('  LOST CITIES',lost)
        open('g%s.log'%p.start['seed'],'a').write(out+'\n')
        p.act('save',file=os.path.abspath('sv/%s_%d'%(p.start['seed'],p.state['turn']))); json.dump({**p.start,'orders':p.orders,'hosts':{k:{**v,'men':sorted(v['men'])} for k,v in p.hosts().items()},'keep':[[list(k),v] for k,v in KEEP.items()]},open('sv/%s_%d.orders'%(p.start['seed'],p.state['turn']),'w'))
