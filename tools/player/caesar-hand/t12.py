B,GV,VS,MD=(164,70),(170,86),(179,73),(237,101); GN,NB,MS,AQ=(221,111),(114,116),(156,120),(278,102)
def ids(*names,at=None): return {u['index'] for u in p.units if any(u['name'].startswith(n) for n in names) and (at is None or p.at(u)==at)}
LEG=("I '","V '","VI '","VII '","VIII '","IX '","X '","XI '","XII '","XIII '","XIV '","XV '")
def garrison(q,n=3):
    g=[u for u in p.here(q,0) if u['name'] in('Roman Auxilia',)]+[u for u in p.here(q,0) if u['name'] in war.FODDER and u['name']!='Roman Auxilia']
    return {u['index'] for u in g[:n]}
