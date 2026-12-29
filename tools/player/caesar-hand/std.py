exec(open('turn.py').read())
AS=(157,51); BB=[B,GV,VS,AS]
def A_house(g, least=.8):
    "A sits in town g and strikes what comes near"
    p.hunt(least=least,sure=.95,among=A['men'],leash=[g]); p.home([g],A['men'])
def rest_free(): return {u['index'] for u in p.units}-set().union(*[h['men'] for h in p.hosts().values()])-ids('Centurion','Scorpio','Onager','Siege','Detach','Citizens','Massacre','Julius')-p.guards(2,KEEP)
KEEP={VS:6,B:4,GV:4,(114,116):3,(156,120):3,(221,111):2,(237,101):2,(278,102):1}
G_=p.guards(2,KEEP)
def rest_free(): return {u['index'] for u in p.units}-set().union(*[h['men'] for h in p.hosts().values()])-ids('Centurion','Scorpio','Onager','Siege','Detach','Citizens','Massacre','Julius')-p.guards(2,KEEP)
def spread():
    "who is over in a town goes where men are short"
    for q,n in KEEP.items():
        c=p.city_at(q)
        if not c: continue
        lack=n-len([u for u in p.here(q,0) if u['name'] in war.FODDER])
        for u in sorted([p.unit(i) for i in rest_free() if p.unit(i)],key=lambda u:p.crow(p.at(u),q)):
            if lack<=0: break
            if u['name'] in('Roman Auxilia','Aedui Auxilia') and u['moves_left']>0 and p.crow(p.at(u),q)<=60 and u['hp']>10 and not p.city_at(p.at(u))==c:
                p.toward(u,q); lack-=1
KEEP[AS]=7
def feed(src=B,name='A',dst=AS,keep=None):
    "the surplus of a town goes after a host"
    g=p.guards(2,KEEP); n=0
    for u in p.here(src,0):
        if u['name']=='Aedui Auxilia' and u['index'] not in g and not any(u['index'] in h['men'] for h in p.hosts().values()):
            p.hosts().setdefault('F',{'men':set(),'goals':[]})['men'].add(u['index']); n+=1
    F=p.host('F')
    home=[i for i in F['men'] if p.at(p.unit(i))==src]
    away=[i for i in F['men'] if p.at(p.unit(i))!=src]
    if away: p.advance(set(away),dst)
    elif len(home)>=10: p.advance(set(home),dst)
    for i in list(F['men']):
        if p.unit(i) and p.at(p.unit(i))==dst: F['men'].discard(i); p.host(name)['men'].add(i)
    return n
def econ_view(): print([(c['name'][:5],'RIOT' if c['disorder'] else '',c['size'],c['building'] and c['building']['name'],c['price']) for c in p.cities])
