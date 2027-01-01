"""Prince practice policy for Ancient Empires 1200 BC, with the original AI as its base."""

import os
from collections import Counter

from skills import LAND, OCEAN
from standard import Build, Garrison, Led, Only, Rates, Tweak
from tactics import View

SCENARIO = 'Scenario/ToT_AE-1200BC/ae-1200b.scn'
CIV = int(os.environ.get('BRONZE_AGE_CIV', '5'))

EGYPTIAN_DEPOTS = (
    'Memphis', 'Thebes', 'Bubastis', 'Tanis', 'Heliopolis', 'Meidum', 'Amarna',
)
COAST = ('Gaza', 'Askelon', 'Ashdod', 'Joppa', 'Acco', 'Tyre', 'Sidon', 'Byblos')
LEVANT = ('Lachish', 'Jerusalem', 'Meggido', 'Jericho', 'Kadesh', 'Damascus',
          'Ugarit', 'Hamath', 'Alalakh', 'Aleppo', 'Senjirli', 'Carchemish', 'Harran')
ANATOLIA = ('Kanesh', 'Melitene', 'Hattusas', 'Alishar', 'Goreme', 'Ancyra')
ASSYRIA = ('Wassugani', 'Suri', 'Mari', 'Nimit Ishtar', 'Halupe', 'Nineveh',
           'Calah', 'Ashur', 'Khorsabad')

class ChariotResearch(Tweak):
    """Use the seat's research goal and follow its legal choice to that goal."""

    reason = 'research Chariot Tactics for the Egyptian reserve'
    advance = 'Chariot Tactics'

    def morning(self, p):
        advance = next((tech['id'] for tech in p.hello['advances'] if tech['name'] == self.advance), None)
        if advance is None or advance in p.state['civ']['advances'] or p.known.get('chariot_goal'):
            return
        p.known['chariot_goal'] = p.act('research_goal', advance=advance)['ok']

    def question(self, p, q):
        if q.get('ask') != 'research':
            return None
        if p.known.get('chariot_goal'):
            return {'answer': q['default']}
        if any(option['id'] == q['default'] and option['text'] == self.advance for option in q['options']):
            return {'answer': q['default']}
        return None


class ChariotMuster(Tweak):
    """Two Egyptian columns, each held at the rally until fit to march."""

    reason = 'muster the Egyptian chariots and hold the towns they win'
    first_size, second_size = 12, 10

    def __init__(self):
        self.rally = None
        self.waves = []
        self.departures = []
        self.held = None
        self.captures = {}
        self.depots = Build(('Chariot IV',), EGYPTIAN_DEPOTS)

    @staticmethod
    def key(u):
        return u['index'], u['id']

    def chariots(self, p):
        kind = p.named_kind('Chariot IV')
        return [u for u in p.units if kind and u['type'] == kind['id']]

    def infantry(self, p, place):
        return [u for u in p.soldiers(place) if p.kind(u)['role'] in (0, 1)
                and p.kind(u)['name'] != 'Chariot IV' and not p.kind(u)['hold']]

    def full(self, p, u):
        return u['hp'] == u['hp_most']

    def observe_towns(self, p):
        now = {p.at(c) for c in p.cities}
        if self.held is not None:
            self.captures = {q: self.captures.get(q, p.state['turn'])
                             for q in sorted((set(self.captures) | (now - self.held)) & now)}
        self.held = now

    def rally_town(self, p):
        if self.rally and p.city_at(self.rally):
            return self.rally
        towns = {c['name']: p.at(c) for c in p.cities}
        for name in ('Gaza', 'Pelusium', 'Tanis'):
            q = towns.get(name)
            if q and (name == 'Tanis' or not any(p.apart(p.at(u), q) <= 1 for u in p.enemies())):
                return q
        if towns.get('Pelusium') or towns.get('Gaza'):
            return towns.get('Pelusium') or towns['Gaza']
        # If the lower Delta is gone, regroup at an owned depot to defend what's left.
        bases = [towns[name] for name in EGYPTIAN_DEPOTS if name in towns]
        return max(bases, key=lambda q: (len(self.infantry(p, q)), len(p.here(q, LAND)), q), default=None)

    def morning(self, p):
        p.blocked.clear()
        self.observe_towns(p)
        self.garrison(p)
        own = {self.key(u): u for u in self.chariots(p)}
        p.mine.update(u['index'] for u in own.values())
        self.rally = self.rally_town(p)
        marching = set()
        for i, wave in enumerate(self.waves):
            alive = [own[key] for key in wave['ids'] if key in own]
            need = self.first_size if not i else self.second_size
            if len(alive) < need // 2:
                wave['reforming'] = True
            if wave.get('reforming') and self.rally and all(p.at(u) == self.rally for u in alive):
                wave['ids'] = []
            marching.update(wave['ids'])
        reserve = [u for ident, u in own.items() if ident not in marching]
        if self.rally:
            self.gather(p, reserve)
        for i, wave in enumerate(self.waves):
            self.march(p, wave, i)

    def gather(self, p, reserve):
        for u in reserve:
            u = p.unit(u['index'])
            if u and p.at(u) != self.rally:
                p.go(u, self.rally)
        ids = {self.key(u) for u in reserve}
        ready = [u for u in self.chariots(p) if p.at(u) == self.rally and self.full(p, u) and self.key(u) in ids]
        vacancy = next((i for i, wave in enumerate(self.waves) if not wave['ids']), len(self.waves))
        need = self.first_size if not vacancy else self.second_size
        if vacancy < 2 and len(ready) >= need:
            self.departures.append((p.state['turn'], len(ready), self.rally))
            wave = {'ids': [self.key(u) for u in ready[:15]], 'anchor': self.rally,
                    'healing': False, 'goal': None}
            if vacancy == len(self.waves):
                self.waves.append(wave)
            else:
                self.waves[vacancy] = wave

    def towns(self, p, names):
        public = {o['city']: (o['x'], o['y']) for o in p.hello['scenario']['objectives']}
        public.update((c['name'], p.at(c)) for c in p.state['seen_cities'])
        return [public[n] for n in names if n in public and not p.city_at(public[n])]

    def goals(self, p, i, start):
        coast = self.towns(p, COAST)
        if not i and coast:
            return sorted(coast, key=lambda q: p.apart(start, q))
        if not i:
            return sorted(self.towns(p, LEVANT), key=lambda q: p.apart(start, q)) or (
                self.towns(p, ASSYRIA) if len(self.waves) == 2 and not self.towns(p, ANATOLIA) else [])
        aleppo = p.place('Aleppo')
        if aleppo and (not p.city_at(aleppo) or p.apart(start, aleppo) > 2 and not self.waves[i].get('at_aleppo')):
            return [aleppo]
        self.waves[i]['at_aleppo'] = True
        return self.towns(p, ANATOLIA) or self.towns(p, ASSYRIA)

    def march(self, p, wave, i):
        def army():
            return [u for u in self.chariots(p) if self.key(u) in wave['ids']]

        for _ in range(24):
            group = army()
            if not group or p.over:
                return
            positions = Counter(p.at(u) for u in group)
            if len(positions) > 1:
                anchor = wave['anchor']
                for u in group:
                    if p.at(u) != anchor and not p.foes_at(anchor) and not p.foreign_city_at(anchor):
                        p.go(u, anchor)
                return
            start = p.at(group[0])
            wave['anchor'] = start
            hurt = sum(not self.full(p, u) for u in group)
            if not hurt:
                wave['healing'] = False
            elif 2 * hurt >= len(group):
                wave['healing'] = True
            if wave['healing'] and p.city_at(start) and not wave.get('reforming'):
                break
            ready = [u for u in group if u['moves_left'] > 0]
            if not ready:
                break
            view = View(p)
            if not wave['healing'] and not wave.get('reforming'):
                for goal in self.goals(p, i, start):
                    step = self.next_step(p, start, goal)
                    if step and (p.foes_at(step) or self.covered(view, group, step)):
                        if self.advance(p, group, step, wave):
                            break
                else:
                    if start in view.home or self.covered(view, group, start):
                        break
                    wave['healing'] = True
                if not wave['healing']:
                    continue
            # Break off a stalled attack before the column can be picked off in the open.
            if wave.get('reforming') and self.rally:
                retreats = [self.rally]
            else:
                retreats = sorted(view.home, key=lambda q: (p.apart(start, q), -len(self.infantry(p, q)), q))
            for town in retreats:
                step = self.next_step(p, start, town)
                if step and not p.foes_at(step) and self.advance(p, group, step, wave):
                    break
            else:
                break
        for u in army():
            p.fortify(u)

    def covered(self, view, group, place):
        if place in view.home or place in view.away and not view.foes_at(place):
            return True
        if view.terrain(place) in (None, OCEAN):
            return False
        threats = [u for u in view.nearby(place) if view.kind(u)['domain'] == LAND
                   and view.apart(view.at(u), place) <= 2]
        if not threats:
            return True
        defender = max(group, key=view.shield)
        defense = (view.ground(place)['defense'] or 2) * view.kind(defender)['defense']
        exposed = sum(view.kind(u)['attack'] > defense for u in threats)
        return exposed < 2 and len(threats) * 2 < len(group)

    def next_step(self, p, start, goal):
        if p.apart(start, goal) == 1:
            return goal
        if start == goal:
            return None
        route = p.way(LAND, start, goal)
        if not route:
            # Try along the known road beyond a visible roadblock, or to the edge of sight.
            near, back = p.field(LAND, start, through=True)
            candidates = [q for q in near if q != start and p.apart(q, goal) < p.apart(start, goal)]
            best = min(candidates, key=lambda q: (p.apart(q, goal), near[q], q), default=None)
            if best:
                while back[best] != start:
                    best = back[best]
                route = [best]
        return route[0] if route else None

    def advance(self, p, group, step, wave):
        if p.terrain(step) in (None, OCEAN) or step in p.blocked:
            return False
        foes = p.foes_at(step)
        if foes:
            ready = [u for u in group if u['moves_left'] >= p.parts]
            if not ready or wave['healing']:
                return False
            odds, lead = max(((p.odds(u, step) or 0, u) for u in ready),
                             key=lambda item: (item[0], -item[1]['index']))
            wave['goal'] = step
            if odds < 0.6:
                if odds < 0.25 or len(ready) < 2 * len(foes) or p.forecast(
                        [(u, u['moves_left']) for u in ready], step) < 0.85:
                    return False
            before = len(p.orders)
            p.attack(lead, step, sure=True)
            return len(p.orders) > before
        if any(u['moves_left'] <= 0 for u in group):
            return False
        before = len(p.orders)
        for u in group:
            moved = p.walk(u, [step])
            if not moved or p.at(moved) != step:
                break
        arrived = [p.unit(u['index']) for u in group]
        if any(u and p.at(u) == step for u in arrived):
            wave['anchor'] = step
        self.observe_towns(p)
        if step in self.captures:
            self.garrison(p, [step])
        return len(p.orders) > before

    def garrison(self, p, places=None):
        for at in self.captures if places is None else places:
            city = p.city_at(at)
            if not city:
                continue
            guards = self.infantry(p, at)
            if len(guards) < 2:
                # Pull spare infantry from nearby towns and bring up men already on the road.
                reserve = [u for u in p.fighters() if p.at(u) != at and u['moves_left'] > 0
                           and u['index'] not in p.mine and p.apart(p.at(u), at) <= 3
                           and u in self.infantry(p, p.at(u))]
                for u in sorted(reserve, key=lambda u: (p.apart(p.at(u), at), u['index'])):
                    if p.city_at(p.at(u)) and len(self.infantry(p, p.at(u))) <= 2:
                        continue
                    moved = p.go(u, at)
                    if moved and p.at(moved) == at:
                        guards.append(moved)
                    if len(guards) >= 2:
                        break
                if len(guards) < 2:
                    self.buy_infantry(p, city)
            for u in guards[:2]:
                p.mine.add(u['index'])
                p.fortify(u)

    def buy_infantry(self, p, city):
        kinds = [p.kinds[k] for k in city['can_build']['units']]
        infantry = [k for k in kinds if k['domain'] == LAND and k['role'] in (0, 1) and not k['hold']
                    and k['defense'] > 1 and k['name'] != 'Chariot IV']
        if not infantry:
            return
        unit = min(infantry, key=lambda k: (k['cost'], -k['defense'], k['id']))
        if (city['building'] or {}).get('unit_type') != unit['id']:
            result = p.act('build', city=city['index'], unit_type=unit['id'])
            if not result.get('ok'):
                return
            city = p.city_at(p.at(city))
        price = city.get('price')
        if price and price <= p.state['civ']['gold']:
            p.act('buy', city=city['index'])

    def judge(self, p, order, part):
        action = order['action']
        if action in ('buy', 'rush'):
            return False  # spend after the garrisons have had their turn
        town = next((c for c in p.cities if c['index'] == order.get('city')), None) if action == 'build' else None
        if town and p.at(town) in self.captures and len(self.infantry(p, p.at(town))) < 2:
            return False
        if action in ('move', 'goto') and not self.waves and order.get('to'):
            u = p.unit(order.get('unit'))
            to = tuple(order['to'])
            if u and p.kind(u)['domain'] == LAND and not p.city_at(to):
                # Home defense and the immediate approaches to the rally stay with the base AI.
                if not any(p.apart(to, p.at(c)) <= 2 for c in p.cities if c['name'] not in COAST[2:]):
                    return False
                foreign = p.foreign_city_at(to)
                if foreign and foreign['name'] not in COAST[:2]:
                    return False

    def evening(self, p):
        self.observe_towns(p)
        self.garrison(p)
        for c in sorted(p.cities, key=lambda c: (c.get('price') or 10**9, c['index'])):
            if c['name'] in EGYPTIAN_DEPOTS and p.state['civ']['gold'] >= (c.get('price') or 10**9):
                order, building = self.depots.wanted(p, c)
                if order and building:
                    p.act('buy', city=c['index'])


class BronzeAge(Led):
    """Play the selected civilization with seat-visible information."""

    SEES = 'seat'

    def __init__(self, scenario, civ, seed, **kwargs):
        if civ == 5:
            self.TWEAKS = (
                Only(Garrison(7, ('Canopus',)), first=1, last=14),
                ChariotResearch(),
                Only(Rates(4, 5), first=1, last=15),
                Only(Rates(7, 0), first=16, last=150),
                Only(Build(('Chariot IV',), EGYPTIAN_DEPOTS), first=12),
                Only(ChariotMuster(), first=16),
            )
        super().__init__(scenario, civ, seed, **kwargs)


PLAYER = BronzeAge
