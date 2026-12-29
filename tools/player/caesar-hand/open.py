exec(open('auto.py').read())
KEEP.clear(); KEEP.update({VS:6,B:5,GV:5,NB:3,MS:3,GN:3,MD:2,AQ:2})
def early():
    p.blocked=set(); p.recruit(keep=0)
    N=p.host('N')
    p.hunt(least=.8,sure=.93,among=N['men'],leash=[GV,B]); 
    free={u['index'] for u in p.units if p.crow(p.at(u),B)<=12}-N['men']-ids('Centurion','Detach','Citizens','Plunder')
    p.hunt(least=.8,sure=.95,among=free,leash=[B,GV])
    p.home([B],free); p.home([GV],N['men']|ids('Plunder','Detach','Onager','Scorpio','Siege')-free)
    p.loot(); p.purse(keep=200,dear=100)
def show():
    print(p.men(168,85,22)); print(p.foes(172,78,18))
def cent(q=B):
    for i in ids('Centurion'):
        u=p.unit(i)
        if p.at(u)!=q and not any(i in h['men'] for h in p.hosts().values()): p.toward(u,q)
BX=(162,44)
def setup():
    global BB,A,EH
    BB=[c for c in (B,GV,AS,BX) if p.city_at(c)]+[h['base'] for h in p.hosts().values() if h.get('base')]
    A=p.host('A'); EH=p.host('E')
def adopt(name,q,r=1,keep=True):
    "who stands about at q and belongs to nobody joins"
    taken=set().union(*[h['men'] for h in p.hosts().values()]); g=p.guards(2,KEEP) if keep else set()
    p.host(name)['men']|={i for i in near(q,r) if i not in taken and i not in g and p.unit(i)['name'] not in('Citizens','Centurion','Gallic Townfolk','Roman Auxilia') and p.kind(p.unit(i))['domain']==0}
def centB():
    "centurions come to Bibracte, by the Forced March where they can"
    for i in ids('Centurion'):
        u=p.unit(i); q=p.at(u)
        if q==B: continue
        c=p.city_at(q)
        if c and any(x['id']==32 for x in c['improvements']) and p.act('airlift',unit=i,to_city=p.city_at(B)['index']).get('ok'): p.look()
