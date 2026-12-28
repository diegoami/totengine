#!/bin/bash
# run4.sh SEED NAME: the first eleven turns
cd "$(dirname "$0")"  # CIVTOT_HOME and SEAT come from outside
(nohup python3 serve.py $1 /tmp/$2.sock > /tmp/$2.out 2>&1 &); sleep 6
timeout 300 ./ask.sh /tmp/$2.sock <<'X'
exec(open('t12.py').read())
print(p.act('rates',tax=6,science=4).get('error')); p.eyes()
p.toward(p.unit(188),(164,70)); p.recruit(); p.hunt()
north=[u for u in p.units if 183<=u['x']<=204 and u['y']>=95 and not u['name'].startswith("XI")]
p.march([u for u in north if u['name'] not in('Detachment','Scorpio','Onager','Siege Tower')],(172,88))
p.march([u for u in p.units if u['name'].startswith('XI')],(172,88))
p.march([p.unit(i) for i in (71,676,187,754,756,755,186,757) if p.unit(i)],(164,70))
p.march([u for u in p.units if u['name'] in('Detachment','Scorpio','Onager','Siege Tower') and u['x']>180],(183,95))
p.said=[]; p.day()
exec(open('blitz.py').read())
north={u['index'] for u in p.units if u['x']>=166 and u['y']>=84 and p.kind(u)['attack'] or u['name'] in('Cretan Archers','Balearic Slingers') and u['x']>166 and u['y']>84}
N=p.host('N'); N['men']=north; N['goals']=[GV]; N['base']=None
p.recruit(); print('genava',act_host('N',strike=2))
free={28,1117,1118,71,755,756,187,754}|{u['index'] for u in p.here(B,0) if u['name']=='Aedui Auxilia'}
p.hunt(least=.8,sure=.95,among=free,leash=[B]); p.home([B],free)
p.home([GV],N['men']); p.home([GV],ids('Plunder'))
p.act('rates',tax=2,science=8); c=p.city_at(GV); p.act('build',city=c['index'],improvement=32) if c else 0
print(brief(compact(p.day())))
X
for t in 3 4 5 6; do timeout 200 ./ask.sh /tmp/$2.sock <<'X'
exec(open('blitz.py').read())
N=p.host('N'); N['men']|=ids("XI",'Roman Cav','Cretan','Balearic')&near(GV,14); N['men']-={186}; N['men']|={600,665}
early3(); print(brief(compact(p.day())))
X
done
timeout 100 ./ask.sh /tmp/$2.sock <<'X'
print(p.men(168,83,16)[:2600]); print(p.foes(170,80,16)[:900]); econ_view(); print(p.state['civ']['researching'],p.state['civ']['advances'])
X
