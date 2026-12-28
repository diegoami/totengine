exec(open('t.py').read())
def house(free, dear=300, keep=200, end=True, bases=None):
    p.standard(bases or BB, free, dear=dear, keep=keep)
    if end: print(p.day())
def near(q,r): return {u['index'] for u in p.units if p.crow(p.at(u),q)<=r}
