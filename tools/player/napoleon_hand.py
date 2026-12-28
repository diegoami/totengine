"""Shorthands for playing Napoléon I by hand: PLAYER_HELPER=tools/player/napoleon_hand.py for `hand.py`, then `py H.NAME(p, ...)`.

Written in the middle of a game, short and without polish; it knows the French seat (6) and that scenario only. What to use is in
`docs/play/handover/player.md`. ENEMY lists whom `sweep` may fight: keep it to powers that are really at war.
"""
from collections import defaultdict,Counter
SEA_=2
def apart(p,a,b): return p.apart(tuple(a),tuple(b))
def nm(u): return u["name"].replace("Régiment de ","").replace("Infanterie ","").replace("Art. à ","")[:9]+("*" if u["veteran"] else "")
def mine(p,x0,x1,y0,y1):
    d=defaultdict(list)
    for u in p.units:
        if x0<=u["x"]<=x1 and y0<=u["y"]<=y1: d[p.at(u)].append(f'{u["index"]}:{nm(u)}{u["hp"] if u["hp"]<u["hp_most"] else ""}/{round(u["moves_left"]/p.parts,1)}')
    return "\n".join(f"{q} {(p.city_at(q) or {}).get('name','')}: {', '.join(v)}" for q,v in sorted(d.items()))
def foes(p,x0,x1,y0,y1):
    d=defaultdict(Counter); C={(c["x"],c["y"]):c for c in p.state["seen_cities"]}
    for e in p.state["seen_units"]:
        if x0<=e["x"]<=x1 and y0<=e["y"]<=y1: d[p.at(e)][(e["owner"],nm(e)+("" if e["hp"]>=e["hp_most"] else str(e["hp"])))]+=1
    for q,c in C.items():
        if x0<=q[0]<=x1 and y0<=q[1]<=y1: d[q]
    return "\n".join(f"{q} {(C.get(q) or {}).get('name','')} {('civ%d size%d walls %s'%(C[q]['owner'],C[q]['size'],C[q]['walled'])) if q in C else ''}: {dict(v)}" for q,v in sorted(d.items()))
def odds(p,q,r=1):
    q=tuple(q); out=[]
    for u in p.units:
        if p.kind(u)["domain"]==0 and p.kind(u)["attack"] and u["moves_left"]>0 and p.apart(p.at(u),q)<=r and p.foes_at(q): out.append((round(p.chance(u,max(p.foes_at(q),key=lambda e:p.defence(e,q,u)*e["hp"]),q,min(p.parts,u["moves_left"])),2),u["index"],nm(u),p.at(u)))
    return sorted(out,reverse=True)
def board(p,x0,x1,y0,y1):
    T="dpgfhmtsjg~ABCDEF"; U={p.at(u) for u in p.units}; E={p.at(e) for e in p.state["seen_units"]}; C={(c["x"],c["y"]):"@" if c["owner"]!=6 else "#" for c in p.state["seen_cities"]}; C.update({p.at(c):"#" for c in p.cities}); o=[]
    for y in range(y0,y1+1):
        l=""
        for x in range(x0,x1+1):
            q=(x,y)
            if (x+y)%2: l+=" "; continue
            s=p.squares.get(q); l+=C.get(q) or ("+" if q in U else "!" if q in E else "?" if not s else (T[s[2]].upper() if s[4] else T[s[2]]))
        o.append(f"{y:3} {l}")
    return "\n".join(o)
def table(p,q,foes=(("A. Line Infantry",0),("A. Line Infantry",1),("A. Foot Artillery",0),("A. Uhlans",0)),us=("Garde Impériale","Régiment de Ligne","Infanterie Légère","Cuirassiers","Lanciers","6 pdr Shells","8 pdr Shells","12 pdr Shells")):
    K={k["name"]:(i,k) for i,k in p.kinds.items()}; q=tuple(q); o=[]
    hp=lambda k:k["hp"] if k["hp"]>=10 else k["hp"]*10
    for f,fv in foes:
        if f not in K: o.append((f,"no such",[n for n in K if n.startswith("A.")])); continue
        i,k=K[f]; d=dict(type=i,name=f,hp=hp(k),hp_most=hp(k),veteran=bool(fv),orders=2,x=q[0],y=q[1]); r={}
        for a in us:
            j,b=K[a]
            for v in (0,1):
                u=dict(p.units[0]); u.update(type=j,name=a,veteran=bool(v),hp=hp(b),hp_most=hp(b),moves_left=b["move"]); r[a[:9]+"*"*v]=round(p.chance(u,d,q),2)
        o.append((f+"*"*fv,k["attack"],k["defense"],r))
    return "\n".join(map(str,o))
def why(p,f,*a):
    import traceback
    try: return f(p,*a)
    except Exception: return traceback.format_exc()[-700:]
def build(p):
    n=Counter(i["name"] for c in p.cities for i in c["improvements"]); I={i["name"]:i for i in p.hello["improvements"]}
    return [(k,v,"cost",I[k]["cost"]*10,"keep",I[k].get("upkeep"),"id",I[k]["id"]) for k,v in n.most_common()]
def econ(p): return dict(gold=p.state["civ"]["gold"],tax=sum(c["tax"] for c in p.cities),up=sum(c["upkeep"] for c in p.cities),sci=sum(c.get("science") or 0 for c in p.cities),sh=sum(c["shields"] for c in p.cities),sup=sum(c["support"] for c in p.cities),riot=[c["name"] for c in p.cities if c["disorder"]],units=len(p.units),cities=len(p.cities),rates={k:p.state["civ"][k] for k in("tax","luxury","science")})
def can(p,name):
    c=next(c for c in p.cities if c["name"]==name); return [p.kinds[t]["name"]+":"+str(p.kinds[t]["cost"]*10) for t in c["can_build"]["units"]],[i for i in c["can_build"]["improvements"]]
KEEPERS={"Paris":(10,22,13,29,15,18,20,2,1,5,7),"Toulouse":(29,13,15,20,5),"Lyon":(29,13,15,20,18,5),"Marseille":(18,15,13,5),"Strasbourg":(13,8,5,14)}
FRONT={"Strasbourg","Metz","Mainz","Köln","Milano","Firenze","Zürich","Kobenhavn","Amsterdam","Anvers","Brest","Toulon","Genova","Torino","Bayonne","Perpignan"}
ORDER=(12,10,6,26,9,25,23,11,14,7,28,3,22,18,4)
def sells(p,order=ORDER,forts=False,calm=True):
    names={i["id"]:i for i in p.hello["improvements"]}; g=n=0; o=[]
    for c in list(p.cities):
        have={i["id"] for i in c["improvements"]}; keep=KEEPERS.get(c["name"],())
        for i in list(order)+([8] if forts and c["name"] not in FRONT else []):
            if i not in have or i in keep: continue
            if i in(14,4,11) and calm and (c["disorder"] or c["unhappy"]>=c["happy"]): continue
            r=p.act("sell",city=c["index"],improvement=i)
            if r.get("ok"): g+=names[i]["cost"]*10; n+=1; o.append(c["name"][:6]+":"+names[i]["name"][:7]); break
    p.look(); return n,g,p.state["civ"]["gold"],o
def moods(p): return [(c["name"][:8],c["size"],"h",c["happy"],"u",c["unhappy"],c["disorder"]) for c in p.cities if c["unhappy"]>=c["happy"]]
def adj(p,q,frm):
    q=tuple(q); f,_=p.field(0,tuple(frm)); return sorted((round(f[s]/p.parts,2),s,p.ground(s)["name"],p.ground(s)["defense"]) for s in p.around(q) if s in f)
def go(p,ids,to):
    o=[]
    for i in ids:
        u=p.unit(i)
        if u: u=p.go(u,tuple(to)); o.append((i,p.at(u) if u else None,round(u["moves_left"]/p.parts,2) if u else 0))
    p.look(); return o
def fire(p,gun,q,n=9):
    """shells out of one gun against the square q"""
    q=tuple(q); o=[]
    for _ in range(n):
        u=p.unit(gun)
        if not u or u["moves_left"]<=0 or not p.foes_at(q): break
        had={x["index"] for x in p.units}; r=p.act("key",key="k",unit=gun); p.look(); new=[x for x in p.units if x["index"] not in had]
        if not new: o.append(("no shell",str(r)[:160])); break
        s=new[0]["index"]; b=[(e["name"][:12],e["hp"]) for e in p.foes_at(q)]; r=p.act("move",unit=s,to=list(q)); p.look(); o.append((new[0]["name"][:6],r.get("outcome") or r.get("error"),[(e["name"][:12],e["hp"]) for e in p.foes_at(q)]))
    return o,p.state["civ"]["gold"]
def hit(p,i,q):
    q=tuple(q); u=p.unit(i)
    if not u: return i,"gone"
    b=[(e["name"][:9],e["hp"]) for e in p.foes_at(q)]; od=p.odds(u,q); r=p.act("move",unit=i,to=list(q),sure=True); p.look(); u=p.unit(i)
    return i,round(od or 0,2),r.get("outcome") or r.get("error"),"was",b,"left",[(e["name"][:9],e["hp"]) for e in p.foes_at(q)],"he",u and (u["hp"],p.at(u),round(u["moves_left"]/p.parts,1)),(p.city_at(q) or {}).get("name")
def enter(p,ids,q):
    q=tuple(q); o=[]
    for i in ids:
        u=p.unit(i)
        if not u or u["moves_left"]<=0: o.append((i,"-")); continue
        r=p.act("move",unit=i,to=list(q),sure=True); p.look(); o.append((i,"in" if p.unit(i) and p.at(p.unit(i))==q else r.get("error") or r.get("outcome")))
    return o,(p.city_at(q) or {}).get("name"),p.state["civ"]["gold"]
def make(p,what):
    """{city: unit or improvement name}"""
    o=[]; K={k["name"]:i for i,k in p.kinds.items()}; I={i["name"]:i["id"] for i in p.hello["improvements"]}
    for n,w in what.items():
        c=next((c for c in p.cities if c["name"]==n),None)
        if not c: o.append((n,"?")); continue
        r=p.act("build",city=c["index"],**({"unit_type":K[w]} if w in K else {"improvement":I[w]})); c=r.get("city") or c; o.append((n[:8],w[:9],c["price"],c["shield_box"],r.get("error")))
    p.look(); return o
def buy(p,*names):
    o=[]
    for n in names:
        c=next(c for c in p.cities if c["name"]==n); r=p.act("buy",city=c["index"]); o.append((n[:8],c["price"],r.get("ok"),r.get("error")))
    p.look(); return o,p.state["civ"]["gold"]
def prices(p): return [(c["name"],c["shields"],c["shield_box"],(c["building"] or {}).get("name"),c["price"]) for c in sorted(p.cities,key=lambda c:-c["shields"]) if c["y"]<1000]
def end(p):
    had={p.at(c):c["name"] for c in p.cities}; ids={u["index"]:(nm(u),p.at(u)) for u in p.units}
    for u in list(p.units):
        if p.kind(u)["domain"]==0 and u["moves_left"]>0 and p.kind(u)["move"]>0 and u["orders"]!=2: p.act("fortify",unit=u["index"])
    p.messages.clear(); p.end_turn(); now={p.at(c) for c in p.cities}
    skip=("GAME TIPS","Naval Report","Coalition Naval")
    m=[x.get("text","").replace("\n"," ").replace("^","")[:260] for x in p.messages if not any(s in x.get("text","") for s in skip)]; p.messages.clear()
    dead=[v for i,v in ids.items() if not p.unit(i)]
    return "\n".join(m)[:3000]+f"\n=== T{p.state['turn']} {p.state['date']} lost towns {[n for q,n in had.items() if q not in now]} lost units {dead} {econ(p)}"

def foot(p,names,w="Régiment de Ligne"): return make(p,{n:w for n in names})
def isgun(p,u): return "Art." in u["name"] or "Mortier" in u["name"]
def near(p,q,x=0): return [u["index"] for u in p.units if p.at(u)==tuple(q)]
def strike(p,q,ids,least=0.6,enter_=True,spot=None):
    """guns to a square beside q and shells; then whoever beats what is left; then in"""
    q=tuple(q); o=[]; ids=[i for i in ids if p.unit(i)]
    land=lambda i:p.kind(p.unit(i))["domain"]==0 and p.kind(p.unit(i))["move"]>0
    ids=[i for i in ids if land(i)]
    def step(i):
        u=p.unit(i)
        if not u or p.apart(p.at(u),q)<=1: return
        f,_=p.field(0,p.at(u),u["moves_left"]); S=[s for s in p.around(q) if s in f and not p.foes_at(s)]
        if S:
            t=min(S,key=lambda s:(f[s],-(p.ground(s)["defense"] or 0))); 
            if u["moves_left"]-f[t]>0 or p.foes_at(q)==[]: p.go(u,spot or t); p.look()
    G=[i for i in ids if isgun(p,p.unit(i))]; shots=wins=0
    for i in G:
        step(i)
    if G and not p.foes_at(q) :
        for i in ids:
            if p.unit(i) and p.apart(p.at(p.unit(i)),q)==1: break
    o.append(("before",Counter(nm(e)+(str(e["hp"]) if e["hp"]<e["hp_most"] else "") for e in p.foes_at(q))))
    for i in G:
        u=p.unit(i)
        while u and u["moves_left"]>=p.parts*0.5 and p.apart(p.at(u),q)==1 and p.foes_at(q):
            had={x["index"] for x in p.units}; p.act("key",key="k",unit=i); p.look(); new=[x for x in p.units if x["index"] not in had]
            if not new: break
            r=p.act("move",unit=new[0]["index"],to=list(q)); p.look(); shots+=1; wins+="won" in str(r.get("outcome")); u=p.unit(i)
    M=[i for i in ids if i not in G and p.unit(i) and p.kind(p.unit(i))["attack"]]
    if not p.foes_at(q) and not any(p.unit(i) and p.apart(p.at(p.unit(i)),q)==1 for i in ids):
        for i in M[:1]: step(i)
    fights=[]
    for _ in range(25):
        if not p.foes_at(q): break
        best=None
        for i in M:
            u=p.unit(i)
            if not u or u["moves_left"]<=0: continue
            f=None
            if p.apart(p.at(u),q)>1:
                f,_=p.field(0,p.at(u),u["moves_left"]); S=[f[s] for s in p.around(q) if s in f and not p.foes_at(s)]
                if not S: continue
                left=u["moves_left"]-min(S)
            else: left=u["moves_left"]
            if left<=0: continue
            c=min(p.chance(u,e,q,min(p.parts,left)) for e in p.foes_at(q))
            if best is None or c>best[0]: best=(c,i)
        if not best or best[0]<least: fights.append(("stop",best and (round(best[0],2),nm(p.unit(best[1]))))); break
        step(best[1]); r=hit(p,best[1],q); fights.append((nm(p.unit(best[1])) if p.unit(best[1]) else "dead",round(best[0],2),"won" in str(r[2])))
    o.append(("shells",shots,"won",wins,"fights",fights,"left",Counter(nm(e)+str(e["hp"]) for e in p.foes_at(q))))
    if enter_ and p.foreign_city_at(q) and not p.foes_at(q):
        for i in sorted(ids,key=lambda i:-(p.unit(i)["moves_left"] if p.unit(i) else 0)):
            u=p.unit(i)
            if u and u["moves_left"]>0 and p.at(u)!=q:
                step(i); u=p.unit(i)
                if u and p.apart(p.at(u),q)==1 and u["moves_left"]>0: p.act("move",unit=i,to=list(q),sure=True); p.look()
    c=p.city_at(q); o.append((c and c["name"],"in it",len(p.here(q,0)),"outside",[(i,nm(p.unit(i)),p.at(p.unit(i)),round(p.unit(i)["moves_left"]/p.parts,1)) for i in ids if p.unit(i) and p.at(p.unit(i))!=q][:14],p.state["civ"]["gold"]))
    return "\n".join(map(str,o))
def rear(p,x=74):
    """who stands idle behind the front, without gendarmes"""
    return [(u["index"],nm(u),p.at(u),(p.city_at(p.at(u)) or {}).get("name"),round(u["moves_left"]/p.parts,1)) for u in p.units if p.kind(u)["domain"]==0 and p.kind(u)["move"]>0 and u["x"]<=x and u["name"] not in("Gendarmes",) and u["y"]<1000]
def chain(p,q,ids):
    """one after another, whatever the odds"""
    q=tuple(q); o=[]
    for i in ids:
        if not p.foes_at(q): break
        u=p.unit(i)
        if not u: continue
        if p.apart(p.at(u),q)>1:
            f,_=p.field(0,p.at(u),u["moves_left"]); S=[s for s in p.around(q) if s in f and not p.foes_at(s) and u["moves_left"]-f[s]>0]
            if not S: o.append((i,"too far")); continue
            p.go(u,min(S,key=lambda s:f[s])); p.look()
        r=hit(p,i,q); o.append((nm(p.unit(i)) if p.unit(i) else "dead",)+r[1:3]+(r[6],r[8]))
    return o
def go(p,ids,to,stop=True):
    """step by step, looking after each; never into a foe that shows itself, never a long way round"""
    to=tuple(to); o=[]
    for i in ids:
        u=p.unit(i)
        if not u: continue
        first=None; note=""
        for _ in range(30):
            u=p.unit(i)
            if not u: note="LOST"; break
            if p.at(u)==to or u["moves_left"]<=0: break
            p.blocked=set(); w=p.way(p.kind(u)["domain"],p.at(u),to)
            if not w: note="no way"; break
            if first is None: first=len(w)
            if len(w)>first+4: note="way round"; break
            if p.foes_at(w[0]): note="foe at %s"%(w[0],); break
            here=p.at(u); r=p.act("move",unit=i,to=list(w[0])); p.look()
            if p.unit(i) and p.at(p.unit(i))==here: note=str(r.get("error"))[:40]; break
            first=len(w)-1 if len(w)-1<first else first
        u=p.unit(i); o.append((i,p.at(u) if u else None,round(u["moves_left"]/p.parts,2) if u else 0)+((note,) if note else ()))
    return o
def T1(p):
    """the first day, as the learning game taught it"""
    o=[sells(p)[:3]]; p.act("rates",tax=7,science=0) if 0 else None
    return o
def S(p,q,ids,least=0.6,enter_=False,**k):
    r=why(p,strike,q,ids,least,enter_,**k); return r if "Trace" in r else r.replace("Counter","")
GUNS=("Paris",)
FEET=("Bordeaux","Toulouse","Toulon","Strasbourg","Nantes","Lyon")
def month(p,keep=600,cav="Cuirassiers",gun="Art. à pied 8lb"):
    s=sells(p,forts=p.state["turn"]>1)[:2]; p.quiet(); pl={n:gun for n in GUNS}; pl.update({n:"Régiment de Ligne" for n in FEET}); pl["Marseille"]=cav
    own={c["name"]:c for c in p.cities}
    for n,c in own.items():
        b=(c["building"] or {}).get("name")
        if n in pl: 
            if b!=pl[n]: make(p,{n:pl[n]})
        elif b!="(Money Market)": make(p,{n:"(Money Market)"})
    o=[]
    for n in GUNS+("Marseille",)+FEET:
        c=next((c for c in p.cities if c["name"]==n),None)
        if c and c["price"] and c["price"]<=(1400 if n in GUNS else 780 if n=="Marseille" else 170) and p.state["civ"]["gold"]-c["price"]>=keep:
            r=p.act("buy",city=c["index"]); p.look(); o.append((n,c["price"],r.get("ok") or r.get("error")))
    return s,o,econ(p)
def news(t): return "\n".join(x for x in t.split("\n") if not any(w in x for w in("Status Report","Emperor Napol","starves","built a unit","SPECIAL","attacked at 58,50")))
def led(p,q,ids):
    """attacks beside a leader: each man is taken in hand first, so that the bonus counts"""
    o=[]
    for i in ids:
        if not p.foes_at(tuple(q)): break
        if not p.unit(i) or p.unit(i)["moves_left"]<=0: continue
        p.act("pick",unit=i); r=hit(p,i,q); o.append((r[1],r[2],r[6],r[8] if len(r)>8 else None))
    return o
def ledfire(p,q,guns):
    q=tuple(q); n=w=0
    for g in guns:
        while p.unit(g) and p.unit(g)["moves_left"]>=p.parts*0.5 and p.foes_at(q) and p.apart(p.at(p.unit(g)),q)==1:
            p.act("pick",unit=g); had={x["index"] for x in p.units}; p.act("key",key="k",unit=g); p.look(); new=[x for x in p.units if x["index"] not in had]
            if not new: break
            p.act("pick",unit=new[0]["index"]); r=p.act("move",unit=new[0]["index"],to=list(q),sure=True); p.look(); n+=1; w+="won" in str(r.get("outcome"))
    return "shells",n,"won",w,Counter(nm(e)+str(e["hp"]) for e in p.foes_at(q))
KEEPN={(58,60):3,(57,55):2,(73,51):1,(58,50):2,(64,52):1,(66,48):1}
HARBOURS={(51,55),(66,90),(43,65),(44,78),(44,72),(36,56),(68,44),(66,48),(40,84),(54,90),(44,60),(68,74),(75,69),(73,81),(64,88)}
def reserves(p,to=(81,57),x=75):
    """whoever stands in the west and is not the one man of a harbour goes to the front"""
    seen=set(); o=[]; kept={}
    for u in sorted(p.units,key=lambda u:(u["veteran"],u["index"])):
        q=p.at(u)
        if p.kind(u)["domain"]!=0 or p.kind(u)["move"]<=0 or u["x"]>x or q[1]>1000 or p.apart(q,(60,55))<=9 or u["name"] in("Gendarmes","Customs Warehouse","Dutch Infantry","Swiss Infantry"): continue
        if q in KEEPN and kept.get(q,0)<KEEPN[q] and not isgun(p,u): kept[q]=kept.get(q,0)+1; continue
        if q in HARBOURS and q not in seen and not isgun(p,u) and "Cuir" not in u["name"]: seen.add(q); continue
        if u["name"]=="Plunder":
            go(p,[u["index"]],(58,60))
            if p.unit(u["index"]) and p.at(p.unit(u["index"]))==(58,60): p.act("disband",unit=u["index"]); p.look()
            continue
        r=go(p,[u["index"]],to); o.append(r[0][:3] if r else None)
    return len(o),o[:40]
def R(p,x0=72,x1=122,y0=34,y1=96):
    """end of the month and the picture after it, short"""
    e=news(end(p)); e="\n".join(x for x in e.split("\n") if x and "restored by scenario" not in x and "COMMUNIQUE" not in x and "rules of the scenario" not in x)
    f="\n".join(l for l in foes(p,x0,x1,y0,y1).split("\n") if "Border" not in l and not l.endswith(": {}") and "'T" not in l and "'Frig" not in l)
    return e[-1700:]+"\n--foes\n"+f+"\n--mine\n"+mine(p,x0,x1,y0,y1)+"\n"+str([c["name"] for c in p.cities if p.at(c) in p.objectives()])+str([(o["name"][:4],o["relation"]) for o in p.state["others"] if o["relation"]=="War"])
def empties(p,x=60):
    """towns near the front with nobody who can defend them"""
    return [(c["name"],p.at(c)) for c in p.cities if c["x"]>=x and c["y"]<1000 and not any(p.kind(u)["domain"]==0 and p.kind(u)["defense"]>=3 and p.kind(u)["move"]>0 and not isgun(p,u) for u in p.here(p.at(c),0))]
def shoot(p,q,r=9):
    """all guns that can still get beside a town or stand there fire at it"""
    gs=[u["index"] for u in p.units if isgun(p,u) and u["moves_left"]>=p.parts*.5 and p.apart(p.at(u),q)<=2]
    return (gs,ledfire(p,q,gs) if gs else None,[(u["name"][:12],u["hp"]) for u in p.foes_at(q)])
def E(p):
    """month: buy, end, short picture of the west, and of Spain"""
    a=month(p,keep=40)
    return str(a[1])+str(a[2]["gold"])+"\n"+R(p,30,92,34,122)
PORTS={"Bordeaux","Nantes","Le Havre","Toulon","Marseille","Calais","Anvers","Amsterdam","Bayonne","La Rochelle","Rennes","Brest","Cherbourg","Toulouse","Perpignan","Nice","Genova","Ajaccio","Venezia","Hanover","Hamburg","Napoli","Taranto","Ancona","Bruxelles","Amiens","Münster","Lyon","Strasbourg"}
def rehome(p):
    """when a town falls, all it supports is lost: regiments in inland towns get their home there, while the town has shields left"""
    names={c["index"]:c["name"] for c in p.cities}; done=[]
    for c in p.cities:
        if c["name"] in PORTS or c["y"]>1000: continue
        room=c["shields"]-c["support"]-1
        for u in sorted(p.here(p.at(c),0),key=lambda u:not isgun(p,u)):
            h=names.get(u.get("home_city"))
            if room<=0 or h is None or h==c["name"] or (h not in PORTS) or u["name"] in("Gendarmes","Plunder"): continue
            if p.act("home_city",unit=u["index"]).get("ok"): room-=1; done.append((nm(u),h,c["name"]))
            p.look()
    return done
LEAD=("Napol","Lannes","Davout","Soult","Murat","Ney","Mass","Eug")
ENEMY={4,7}  # Spain and England; never a power at peace
def fightable(p,u): return p.kind(u)["domain"]==0 and p.kind(u)["move"]>0 and u["moves_left"]>0 and not any(u["name"].startswith(l) for l in LEAD) and u["name"] not in("Plunder","Gendarmes")
def reach(p,u,q):
    f,_=p.field(0,p.at(u),u["moves_left"]); S=[(f[s],s) for s in p.around(q) if s in f and not p.foes_at(s)]
    if p.apart(p.at(u),q)==1: return 0,p.at(u)
    return min(S) if S else None
def sweep(p,least=.85,x0=30,x1=122,y0=34,y1=124,hold=()):
    log=[]; bad=set()
    for _ in range(60):
        Q=sorted({p.at(e) for e in p.state["seen_units"] if e["owner"] in ENEMY and x0<=e["x"]<=x1 and y0<=e["y"]<=y1 and p.foes_at(p.at(e))}); did=False
        for q in Q:
            if q in bad: continue
            town=p.foreign_city_at(q)
            guns=[]
            for u in p.units:
                if isgun(p,u) and u["moves_left"]>=p.parts*.5 and p.apart(p.at(u),q)<=5:
                    r=reach(p,u,q)
                    if r and u["moves_left"]-r[0]>=p.parts*.5: guns.append((r[0],u["index"],r[1]))
            best=None
            for u in p.units:
                if isgun(p,u) or not fightable(p,u) or not p.kind(u)["attack"] or u["index"] in hold or p.apart(p.at(u),q)>12: continue
                r=reach(p,u,q)
                if not r or u["moves_left"]-r[0]<=0: continue
                c=min(p.chance(u,e,q,min(p.parts,u["moves_left"]-r[0])) for e in p.foes_at(q))
                if best is None or c>best[0]: best=(c,u["index"])
            if best and best[0]>=least and (not town):
                a=strike(p,q,[best[1]],least,False); log.append((q,nm(p.unit(best[1])) if p.unit(best[1]) else "DEAD",round(best[0],2))); did=True; break
            if guns and len(p.foes_at(q))<=3:
                g=min(guns); 
                if p.apart(p.at(p.unit(g[1])),q)>1: go(p,[g[1]],g[2])
                r=ledfire(p,q,[g[1]]); log.append((q,"gun",r[1],r[3])); did=r[1]>0
                if not did: bad.add(q)
                break
            bad.add(q)
        if not did and all(q in bad for q in Q): break
    return log
def home(p,x0=30,x1=122,y0=34,y1=124,least=1):
    """whoever stands in the open goes into a town he can reach, the emptiest first; then empty towns are filled from full ones"""
    out=[]; men=lambda q:[u for u in p.here(q,0) if p.kind(u)["defense"]>=3 and p.kind(u)["move"]>0 and not isgun(p,u) and u["name"]!="Gendarmes" and not any(u["name"].startswith(l) for l in LEAD)]
    T=[p.at(c) for c in p.cities if x0<=c["x"]<=x1 and y0<=c["y"]<=y1]
    for u in sorted(p.units,key=lambda u:-u["moves_left"]):
        q=p.at(u)
        if p.kind(u)["domain"]!=0 or p.kind(u)["move"]<=0 or u["moves_left"]<=0 or q in T or not(x0<=q[0]<=x1 and y0<=q[1]<=y1): continue
        f,_=p.field(0,q,u["moves_left"]); S=[t for t in T if t in f]
        if S: t=min(S,key=lambda t:(len(men(t))>=2 if not isgun(p,u) else -len(men(t)),len(men(t)) if not isgun(p,u) else 0,f[t])); go(p,[u["index"]],t); out.append((nm(p.unit(u["index"])) if p.unit(u["index"]) else "?",p.city_at(t)["name"]))
    for t in T:
        if men(t): continue
        C=[]
        for s in T:
            m=men(s)
            if len(m)<=least+(2 if s==(58,60) else 0): continue
            for u in m:
                if u["moves_left"]>0:
                    f,_=p.field(0,s,u["moves_left"])
                    if t in f: C.append((-len(m),f[t],u["index"]))
        if C: i=min(C)[2]; n=nm(p.unit(i)); go(p,[i],t); out.append((n,"->",p.city_at(t)["name"]))
    return out
TRACK={"Danish":None}
def allies(p):
    """second map: who stands on a crossing goes over; the others walk one square on along their track (towards the row or column of their town)"""
    o=[]; T={(58,1084):("Garde","Hussars","Soult","Murat","Davout","Lannes","Napol","Ney","Mass"),(78,1104):("Italian",),(116,1070):("Polish",),(87,1091):("Bavarian",),(95,1127):("Neapol","Murat"),(85,1054):("Danish",)}
    for u in list(p.units):
        q=p.at(u)
        if q[1]<=1000 or u["moves_left"]<=0 or p.kind(u)["domain"]!=0: continue
        r=p.act("cross",unit=u["index"]); p.look()
        if r.get("ok"): o.append((nm(u),"over",p.at(p.unit(u["index"])) if p.unit(u["index"]) else None)); continue
        t=next((t for t,n in T.items() if any(u["name"].startswith(x) for x in n) and (t!=(58,1084) or q[1]==1084)),None)
        if t and t!=q:
            s=(q[0]+(0 if q[0]==t[0] else 2 if t[0]>q[0] else -2),q[1]) if q[1]==t[1] else (q[0],q[1]+(2 if t[1]>q[1] else -2))
            r2=p.act("move",unit=u["index"],to=list(s)); p.look(); o.append((nm(u),q,s,r2.get("ok") or r2.get("error"),r.get("error")))
        else: o.append((nm(u),q,"stays",r.get("error")))
    return o
