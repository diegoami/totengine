"""Read-only seat analysis. Only observe() updates the notebook, never query()."""
import json
from collections import defaultdict
from types import SimpleNamespace

import tactics
from army import loss_sites
from seat import Seat


class View(SimpleNamespace):
    """No pipe, callbacks, random source or order interface."""
    apart, step, around, ground = Seat.apart, Seat.step, Seat.around, Seat.ground

    def __init__(self, seat):
        super().__init__(**{k: getattr(seat, k) for k in
                           ('state', 'hello', 'kinds', 'parts', 'width', 'flat', 'squares', 'civ')})


def xy(obj):
    return obj['x'], obj['y']


def select(rows, args):
    if not args:
        return rows
    key = ' '.join(args).casefold()
    found = [r for r in rows if key in (str(r['index']), r.get('city', r.get('name', '')).casefold())]
    if len(found) != 1:
        raise ValueError('use a known, unique city name or index')
    return found


def victory(p, memory):
    scenario = p.hello['scenario']
    limits = scenario.get('thresholds') or {}
    last = scenario.get('last_turn')
    own = {xy(c) for c in p.state['cities']}
    foreign = {xy(c): c['owner'] for c in p.state['seen_cities']}
    rows = []
    for c in scenario.get('objectives', []):
        at = xy(c)
        status = ('razed' if at in memory.razed else 'held' if at in own else
                  'lost' if at in memory.ever else 'known foreign' if at in foreign else 'unknown')
        rows.append(dict(c, status=status, last_known_owner=p.civ if at in own else
                         None if status == 'razed' else foreign.get(at)))
    score = sum(c['points'] for c in rows if c['status'] == 'held')
    available = sum(c['points'] for c in rows if c['status'] != 'razed')
    goal = limits.get('marginal_victory')
    if limits.get('protagonist') not in (None, p.civ) or not rows:
        goal = None
    margin = score - goal if goal is not None else None
    for c in rows:
        if c['status'] == 'held':
            c['score_if_lost'] = score - c['points']
    return dict(turn=p.state['turn'], remaining=last-p.state['turn'] if last else None,
                thresholds=limits or None, held=score, target=goal, margin=margin,
                required=max(0, -margin) if margin is not None else None,
                available_upper_bound=available,
                advice=('threshold unknown or another protagonist' if margin is None else
                        'hold through deadline' if margin >= 0 else
                        'insufficient listed points' if available < goal else 'gain points'),
                objectives=rows)


class Memory:
    def __init__(self):
        self.contacts, self.positions, self.stalls, self.prices = {}, {}, {}, {}
        self.history, self.events, self.owned, self.relations = {}, [], None, {}
        self.ever, self.razed = set(), set()

    def snapshot(self):
        """JSON values alongside a local hand checkpoint. Never serialize a seat."""
        return dict(contacts=list(self.contacts.values()), stalls=list(self.stalls.items()),
                    prices=list(self.prices.items()), history=list(self.history.values()),
                    events=self.events, ever=sorted(self.ever), razed=sorted(self.razed))

    def restore(self, p, data):
        self.contacts = {u['index']: u for u in data['contacts']}
        self.history = {row['turn']: row for row in data['history']}
        self.events = data['events']
        self.ever = set(map(tuple, data['ever']))
        self.razed = set(map(tuple, data['razed']))
        self.prices = {tuple(at): q for at, q in data['prices']}
        self.observe(p)
        self.stalls = dict(data['stalls'])

    def observe(self, p, action=None, order=None, result=None, messages=()):
        s, r, o = p.state, result or {}, order or {}
        turn = s['turn']
        owned = {xy(c): c['name'] for c in s['cities']}

        def note(kind, **detail):
            self.events.append(dict(turn=turn, kind=kind, **detail))

        if self.owned is not None:
            for at, name in self.owned.items():
                if at not in owned:
                    note('lost', city=name, at=at)
            for at, name in owned.items():
                if at not in self.owned:
                    note('acquired', city=name, at=at)
        self.owned = owned
        self.ever.update(owned)
        outcome = (r.get('outcome') or '').split()
        if len(outcome) == 3 and outcome[0] == 'occupied' and outcome[2] == '1' and o.get('to'):
            self.razed.add(tuple(o['to']))
            note('razed', at=o['to'])
        for m in messages:
            if m.get('section') == 'CITYCAPTURE' and m.get('text','').endswith('razed true'):
                self.razed.add(xy(m))
            if m.get('section') in ('ATTACKED', 'CITYCAPTURE'):
                note(m['section'], detail={k: v for k,v in m.items() if k != 'text'})
        for c in s['others']:
            if self.relations.get(c['civ'], c['relation']) != c['relation']:
                note('relation', contact=c)
            self.relations[c['civ']] = c['relation']
        for u in s['seen_units']:
            self.contacts[u['index']] = dict(u, seen_turn=turn)
        now = {u['index']: (u.get('id'), u['type'], xy(u)) for u in s['units']}
        for i in list(self.stalls):
            if i not in now or now[i] != self.positions.get(i):
                del self.stalls[i]
        i = o.get('unit')
        if r.get('won') is not None:
            note('combat', unit=i, won=r['won'], to=o.get('to'))
        elif action in ('goto', 'move') and i in now and now[i] == self.positions.get(i):
            self.stalls[i] = self.stalls.get(i, 0) + 1
            note('no displacement', unit=i, to=o.get('to'), error=r.get('error'))
        self.positions = now
        if action == 'price' and r.get('price') is not None:
            city = next((c for c in s['seen_cities'] if c['index'] == o['city']), None)
            if city:
                self.prices[xy(city)] = dict(turn=turn, quoted=r['price'], unit=i)
        if action in ('buy','sell','incite','bribe') and r.get('ok'):
            note(action, city=o.get('city'), gold_after=s['civ']['gold'])
        if turn not in self.history:
            garrisons = tactics.garrisons(p)
            note('opening guards', cities=[dict(city=g['city'], defenders=g['defenders'],
                                                 short=g['short'], threats=g['threats']) for g in garrisons],
                 travelling=[u['index'] for u in s['units'] if u.get('orders') == 12])
        self.history[turn] = dict(turn=turn, gold=s['civ']['gold'], held=victory(p, self)['held'],
                                  visible=len(s['seen_units']))


def economy(p, guards):
    gold = p.state['civ']['gold']
    cities = p.state['cities']
    def total(key):
        if all(c.get(key) is not None for c in cities):
            return sum(c[key] for c in cities)
    tax, upkeep = total('tax'), total('upkeep')
    net = tax-upkeep if None not in (tax, upkeep) else None
    priority = {g['index']: (-bool(g['threats']), -g['points'], -g['short'])
                for g in guards if g['short'] and (g['points'] or g['threats'])}
    builds, sales = [], []
    for c in cities:
        price = c.get('price')
        builds.append(dict(city=c['name'], index=c['index'], priority=c['index'] in priority,
                           building=(c.get('building') or {}).get('name'), turns=c.get('turns'),
                           shields=c.get('shields'), price=price, no_price=c.get('no_price'),
                           gold_after=gold-price if price is not None else None,
                           disorder=c.get('disorder'), food=c.get('food'), support=c.get('support')))
        for item in c.get('improvements', []):
            if not item['wonder']:
                sales.append(dict(city=c['name'], **item))
    builds.sort(key=lambda b: (priority.get(b['index'], (1,)), b['index']))
    reserve = next((b['price'] for b in builds if b['priority'] and b['price'] is not None), None)
    return dict(gold=gold, tax=tax, upkeep=upkeep, estimated_net=net,
                projected_5_turns=gold+5*net if net is not None else None,
                first_priority_build_cost=reserve, builds=builds, sale_candidates=sales)


def intelligence(p, memory):
    visible = {u['index'] for u in p.state['seen_units']}
    relations = {c['civ']: c['relation'] for c in p.state['others']}
    rows = []
    for i, u in memory.contacts.items():
        k = p.kinds.get(u['type'], {})
        rows.append(dict(u, status='visible' if i in visible else 'last seen',
                         attack=k.get('attack'), relation=relations.get(u['owner']),
                         full_move=(k.get('move') or 0)/p.parts))
    return rows


def losses(memory, turn):
    def reports():
        for event in reversed(memory.events):
            if event['turn'] <= turn - 10:
                break
            if event['kind'] == 'ATTACKED':
                d = event['detail']
                yield event['turn'], xy(d), len(d['lost'])
            elif event['kind'] == 'combat' and not event['won'] and event['to']:
                yield event['turn'], event['to'], 1
    return loss_sites(reports(), turn)


def warnings(p, memory):
    """Retain a brief warning when a contact disappears. Never use it as a defender."""
    old = [u for u in intelligence(p, memory) if u['status'] == 'last seen' and u['attack']
           and u['relation'] not in ('Alliance', 'Peace', 'CeaseFire')
           and p.state['turn'] - u['seen_turn'] <= 3]
    rows = []
    for c in p.state['cities']:
        near = [u for u in old if c['y']//1024 == u['y']//1024 and p.apart(xy(c), xy(u)) <= 5]
        if near:
            rows.append(dict(city=c['name'], count=len(near), latest=max(u['seen_turn'] for u in near)))
    return sorted(rows, key=lambda row: -row['count'])


def exposed(p):
    groups = defaultdict(list)
    for u in p.state['units']:
        groups[xy(u)].append(u)
    cities = {xy(c) for c in p.state['cities']}
    out = []
    for at, group in groups.items():
        if at in cities:
            continue
        nearby = [u['index'] for u in p.state['seen_units'] if at[1]//1024 == u['y']//1024
                  and p.kinds[u['type']].get('attack') and p.apart(at, xy(u)) <= 3]
        if nearby:
            out.append(dict(at=at, units=[u['index'] for u in group], nearby=nearby,
                            transports=[u['index'] for u in group if p.kinds[u['type']].get('hold')]))
    return out


COMMANDS = set(tactics.COMMANDS) | set("""
report conditions victory objectives changes urgent checklist history losses threats enemies exposed fronts blocked idle
economy budget spending production rush sellable support diplomacy diplomats incite-info bribes missions
""".split())


def query(p, m, command, args=()):
    s = p.state
    if command in tactics.COMMANDS:
        return tactics.query(p, command, list(args))
    v = victory(p, m)
    if command == 'conditions':
        level = p.hello.get('difficulty')
        cities = s['cities']
        return dict(difficulty=level, native=p.hello.get('difficulty_of_file', level),
                    barbarians=p.hello.get('barbarian_level'),
                    human_attack_factor=None if level is None else 2 if level == 0 else 1,
                    incoming_attack_factor=None if level is None else 0.5 if level <= 1 else 1,
                    scope="Ordinary non-barbarian battles between this human seat and AI. "
                          "Strength adjustments, not probabilities. Other modifiers still apply.",
                    target=v['target'], current=v['held'], needed=v['required'],
                    remaining=v.get('remaining'),
                    stagnant=[c['name'] for c in cities if c.get('food') is not None and c['food'] <= 0],
                    funded=[c['name'] for c in cities if c.get('required')
                            and c.get('shield_box', 0) >= c['required']],
                    disorder=[c['name'] for c in cities if c.get('disorder')])
    if command == 'objectives':
        return v['objectives']
    del v['objectives']
    if command == 'victory':
        return v
    if command == 'losses':
        return losses(m, s['turn'])
    if command == 'history':
        return dict(turns=list(m.history.values()), events=m.events)
    recent = [e for e in m.events if e['turn'] >= s['turn']-1 and e['kind'] != 'opening guards']
    if command == 'changes':
        return dict(previous=m.history.get(s['turn']-1), current=m.history.get(s['turn']), events=recent)
    idle = [u['index'] for u in s['units'] if u['moves_left'] > 0 and u.get('orders', -1) == -1]
    if command == 'idle':
        return idle
    if command == 'blocked':
        return dict(orders_without_displacement=m.stalls, cause='unknown')
    if command == 'enemies':
        return intelligence(p, m)
    if command == 'exposed':
        return exposed(p)
    if command == 'diplomacy':
        return s['others']
    diplomats = [u for u in s['units'] if p.kinds[u['type']].get('role') == 6]
    if command == 'diplomats':
        return diplomats
    guards = tactics.garrisons(p)
    if command in ('fronts', 'threats'):
        contacts = {u['index']: u for u in intelligence(p, m) if u['status'] == 'visible'}
        view = tactics.View(p)
        places = {c['index']: xy(c) for c in s['cities']}
        rows = []
        for g in select(guards, args):
            if g['threats'] or args:
                estimates = view.danger(places[g['index']], routes=bool(args))
                rows.append(dict(g, estimates=estimates, contacts=[contacts[e['unit']] for e in estimates]))
        return rows
    money = economy(p, guards)
    builds = money.pop('builds')
    sales = money.pop('sale_candidates')
    if command in ('economy','budget'):
        return money
    if command in ('production', 'rush', 'support', 'spending'):
        return [b for b in select(builds,args) if command != 'rush' or b['price'] is not None]
    if command == 'sellable':
        return dict(candidates=sales, caveat='sale legality and consequences unknown')
    if command in ('incite-info','bribes','missions'):
        points = {xy(c): c['points'] for c in p.hello['scenario']['objectives']}
        out = []
        for c in select(s['seen_cities'],args):
            quote = m.prices.get(xy(c))
            reserve = money['first_priority_build_cost']
            trips = []
            if args:
                view = tactics.View(p)
                for u in diplomats:
                    trip = view.path(u, xy(c))
                    if trip:
                        trips.append(dict(unit=u['index'], turns_to_contact=trip['turns_estimate'],
                                          exposed_steps=trip['exposed_steps']))
            out.append(dict(city=c['name'], index=c['index'], owner=c['owner'], points=points.get(xy(c),0),
                            routes_to_contact=trips if args else None,
                            previously_held=xy(c) in m.ever, last_quote=quote,
                            after_quote_and_reserve=money['gold']-quote['quoted']-reserve
                            if quote and reserve is not None else None,
                            nearest_by_distance=sorted((p.apart(xy(u),xy(c)),u['index']) for u in diplomats
                                                       if u['y']//1024 == c['y']//1024)[:3]))
        return dict(cities=out, caveat='legality, incident risk and current prices unknown; use price U CITY adjacent')
    if command not in ('report','urgent','checklist'):
        raise ValueError('unknown advisor command')
    urgent = [g for g in guards if g['short'] or g['threats']]
    urgent.sort(key=lambda g: (-bool(g['threats'] and g['short']), -g['points'], -g['short']))
    risks = exposed(p)
    lost = {tuple(e['at']): e['turn'] for e in m.events if e['kind'] == 'lost'}
    recovery = [dict(city=c['city'], points=c['points'], turns_since_loss=s['turn']-lost[xy(c)])
                for c in victory(p, m)['objectives'] if c['status'] == 'lost' and xy(c) in lost]
    return dict(**v, repeated_losses=losses(m,s['turn'])[:3], last_seen_risk=warnings(p, m), lost_objectives=recovery, gold=money['gold'], estimated_net=money['estimated_net'],
                city_alerts=len(urgent), priorities=urgent[:4], exposed_groups=len(risks),
                nearby_risk=risks[:3], rush_options=[(b['city'],b['building'],b['price']) for b in builds
                                                    if b['priority'] and b['price'] is not None][:3],
                city_trouble=[b['city'] for b in builds if b['disorder'] or (b['food'] or 0)<0],
                idle=len(idle), repeated_no_progress=[i for i,n in m.stalls.items() if n>=2],
                changes=[e for e in recent if e['kind'] in ('lost','acquired','relation')][-4:])


def render(p, memory, words):
    structured = words[0] == 'json'
    if structured:
        words = words[1:]
    command = words[0] if words else 'report'
    try:
        data = query(View(p), memory, command, words[1:])
    except ValueError as exc:
        if structured:
            return json.dumps(dict(command=command, turn=p.state['turn'], error=str(exc)))
        raise
    if structured:
        return json.dumps(dict(command=command, turn=p.state['turn'], data=data), ensure_ascii=False)
    if command in ('report','urgent','checklist'):
        d = data
        lines = [f"T{d['turn']} | {d['remaining']} turns left | points {d['held']}/{d['target']} | {d['advice']}",
                 f"Gold {d['gold']} (est. net {d['estimated_net']}) | city alerts {d['city_alerts']} (estimates)"]
        for g in d['priorities']:
            lines.append(f"  {g['city']} #{g['index']} ({g['points']} pts) guards {len(g['defenders'])}/{g['need']} | nearby {g['threats']}")
        for key in ('changes','repeated_losses','last_seen_risk','lost_objectives','nearby_risk','rush_options','city_trouble','repeated_no_progress','idle'):
            if d[key]:
                value = d[key]
                if isinstance(value, list) and len(value) > 4:
                    value = f"{value[:4]} (+{len(value)-4} more)"
                lines.append(f"{key.replace('_',' ')} {value}")
        return '\n'.join(lines).replace('None', '?')
    if isinstance(data, dict):
        data = {k: (v[:8] + [f"+{len(v)-8} more; use json {command}"] if isinstance(v,list)
                    and len(v)>8 else v) for k,v in data.items()}
    rows = data if isinstance(data,list) else [data]
    return '\n'.join(json.dumps(r,ensure_ascii=False) for r in rows[:12]) + (
        f'\n{len(rows)-12} more; use json {command}' if len(rows)>12 else '') or 'none'
