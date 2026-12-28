"""Caesar's helpers: hunt what stands in the open, storm, come home to a camp, recruit. The goals are given from outside."""
import sys, json, os, math, heapq
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skills import Player, LAND, AIR, SEA, battle
ALPINE, IGNORE = 0x200, 0x2
GUNS = {'Cretan Archers': ('Arrows', 2), 'Balearic Slingers': ('Stones', 1), 'Scorpio': ('Bolt', 3), 'Onager': ('Boulders', 4)}
WORTH = {'Julius Caesar': 400, 'Titus Labienus': 200, 'Marc Antony': 200, 'Centurion': 40, 'Siege Tower': 40, 'Scorpio': 60, 'Onager': 45, 'Detachment': 30}
FODDER = ('Roman Auxilia', 'Aedui Auxilia', 'Belgae Swordsmen', 'Lexovii Spearmen', 'Aquitani Spearmen', 'Germanic Axemen', 'Roman Cavalry', 'Gallic Cavalry', 'Batavian Horse', 'Chariot Mercenaries')


class Caesar(Player):
    def __init__(self, *a, **k):
        self.camp_of, self.said = {}, []
        super().__init__(*a, **k)
        self.rivers = True

    def say(self, *t):
        self.said.append(' '.join(map(str, t)))

    def on_question(self, q):
        if q['ask'] == 'emissary':
            return {'answer': 0}
        return super().on_question(q)

    def worth(self, u):
        return 120 if self.kind(u)['name'][:2] in ('I ', 'V ', 'VI', 'IX', 'X ', 'XI', 'XV') else WORTH.get(u['name'], 0) or self.kind(u)['cost'] or 1

    # ways: alpine units go everywhere at one step's cost, and nobody stops for a unit of ours
    def reach(self, u, most=None, start=None):
        k, start = self.kind(u), start or self.at(u)
        alpine, free = k['flags'] & ALPINE, k['flags'] & IGNORE
        most = u['moves_left'] if most is None else most
        key = (start, bool(alpine), bool(free), most, len(self.blocked), getattr(self, 'unknown', 48), getattr(self, 'ghost', False))
        kept = self.__dict__.setdefault('_kept', {})
        if key in kept:
            return kept[key]
        foes = self._foes
        best, back, heap = {start: 0}, {}, [(0, start)]
        while heap:
            d, p = heapq.heappop(heap)
            if d > best[p]:
                continue
            ghost = getattr(self, 'ghost', False)
            zoc = p in self._zoc and not free and not ghost
            for q in self.around(p):
                if self.terrain(q) is None:
                    if most < 10 ** 5:
                        continue
                    n = d + getattr(self, "unknown", 48)  # nobody has been there: neither good nor bad
                    if n < best.get(q, 10 ** 9):
                        best[q], back[q] = n, p
                        heapq.heappush(heap, (n, q))
                    continue
                if q in foes and not ghost or q in self.blocked or self.terrain(q) == 10 or self.ground(q)['closed'] and not alpine:
                    if not (self.terrain(q) == 10 and self.city_at(q)):
                        continue
                if zoc and q in self._zoc and q not in self._ours:
                    continue
                c = self.cost(LAND, p, q)
                if alpine:
                    c = min(c, 2)
                n = d + c
                if d >= most:
                    continue
                if n < best.get(q, 10 ** 9):
                    best[q], back[q] = n, p
                    heapq.heappush(heap, (n, q))
        kept[key] = best, back
        return best, back

    def eyes(self):
        "what stands where, reckoned once after each change"
        quiet = self.peaceful()
        self._kept = {}
        self._stacks = {}
        for f in self.state['seen_units']:
            self._stacks.setdefault(self.at(f), []).append(f)
        self._hers = {self.at(c): c for c in self.state['seen_cities']}
        self._foes = set(self._stacks) | set(self._hers)
        self._war = {q for q, l in self._stacks.items() if l[0]['owner'] not in quiet}
        self._ours = {self.at(u) for u in self.units} | {self.at(c) for c in self.cities}
        self._zoc = set()
        for q in self._stacks:
            if any(self.kind(f)['domain'] == 0 for f in self._stacks[q]):
                self._zoc |= set(self.around(q))

    def walk(self, u, way):
        """Step by step, and never into somebody who shows himself only now."""
        i = u['index']
        for p in way:
            u = self.unit(i)
            if not u or u['moves_left'] <= 0 or self.over:
                break
            if self.foes_at(p) or self.foreign_city_at(p):
                break
            before = u['hp']
            r = self.act('move', unit=i, to=list(p))
            if r['type'] == 'game_over':
                return None
            if not r['ok'] or 'attack' in str(r.get('outcome')):
                if 'attack' in str(r.get('outcome')):
                    self.say(f"  AMBUSH at {p}: {r.get('outcome')}")
                    self.look()
                self.blocked.add(p)
                break
        return self.unit(i)

    def path(self, back, start, goal):
        out = [goal]
        while out[-1] != start:
            out.append(back[out[-1]])
        return out[-2::-1]

    def chance(self, u, d, p, left=None):
        """As the original has it: Partisans' slot (the tower) strikes eightfold at what cannot attack."""
        k, e = self.kind(u), self.kind(d)
        left = u['moves_left'] if left is None else left
        a = k['attack'] * 8
        if u['veteran']:
            a += a // 2
        a = a * min(left, self.parts) // self.parts
        if u['type'] == 9 and not e['attack']:
            a *= 8
        return battle(a, self.defence(d, p, u), -(-(d['hp'] or 10) // k['firepower']), -(-(u['hp'] or 10) // e['firepower']))

    def worst(self, u, q, left=None, hp=None):
        v = u if hp is None else {**u, 'hp': hp}
        return min((self.chance(v, f, q, left) for f in self._stacks.get(q, ())), default=1.0)

    def hunt(self, least=0.8, sure=0.97, among=None, targets=None, leash=None, rounds=200, city=False):
        """Again and again the best attack in reach; `leash`: a camp to which there must be movement to return."""
        tired = set()
        won = lost = 0
        for _ in range(rounds):
            if self.over:
                break
            self.eyes()
            best = None
            home = {}
            for u in self.units:
                if u['index'] in tired or among is not None and u['index'] not in among or u['moves_left'] <= 0:
                    continue
                k = self.kind(u)
                if not k['attack'] or k['domain'] != LAND or u['hp'] < (0.55 if self.worth(u) >= 100 else 0.35) * u['hp_most']:
                    continue
                limit = sure if self.worth(u) >= 100 else 0.93 if u['type'] == 9 else least
                field, back = self.reach(u)
                for q in (targets if targets is not None else self._war):
                    if q not in self._stacks or (q in self._hers and not city) or q not in self._war:
                        continue
                    if u['type'] == 9 and any(self.kind(f)['attack'] for f in self._stacks[q]):
                        continue
                    spot = min((r for r in self.around(q) if r in field and r not in self._foes), key=lambda r: field[r], default=None)
                    if spot is None:
                        continue
                    left = u['moves_left'] - field[spot]
                    if left < 2:
                        continue
                    if leash:
                        need = min((self.crow(spot, c) for c in leash), default=0) * self.parts
                        if left - self.parts < need:
                            continue
                    o = self.worst(u, q, left)
                    if o < limit:
                        continue
                    gain = sum(self.kind(f)['cost'] or 1 for f in self._stacks[q]) + 2
                    if any(f['name'] in ('Migration', 'Helvetii Refugees', 'Gallic Townfolk', 'Germanic Village', 'Holy Site') for f in self._stacks[q]):
                        gain += 20
                    score = gain * o - (1 - o) * self.worth(u) - field[spot] / 80 - self.worth(u) / 400
                    if best is None or score > best[0]:
                        best = (score, u, q, spot, back, o)
            if not best:
                break
            score, u, q, spot, back, o = best
            i = u['index']
            if spot != self.at(u):
                u = self.walk(u, self.path(back, self.at(u), spot))
                if not u or self.at(u) != spot:
                    tired.add(i)
                    continue
            n = len(self._stacks[q])
            who = self._stacks[q][0]['name']
            r = self.act('move', unit=i, to=list(q))
            if r.get('won') is None:
                self.say('  no fight', u['name'], q, r.get('error') or r.get('outcome'))
                tired.add(i)
                if self.over:
                    break
                self.look()
                continue
            won += bool(r['won'])
            lost += not r['won']
            if not r['won']:
                self.say(f"  LOST {u['name']} at {q} against {who} ({o:.2f})")
        if won or lost:
            self.say(f'  hunt: {won} won, {lost} lost')
        return won, lost

    def crow(self, a, b):
        return (abs(a[0] - b[0]) + abs(a[1] - b[1]) + 1) // 2

    def shoot(self, targets, among=None, stop=None):
        """Every gun within range of a target shoots until it is spent or nobody is left."""
        n = w = 0
        for g in [u for u in self.units if u['name'] in GUNS and (among is None or u['index'] in among)]:
            ammo, far = GUNS[g['name']]
            while True:
                self.eyes()
                g = self.unit(g['index'])
                if not g or g['moves_left'] <= 0:
                    break
                near = [q for q in targets if q in self._war and q in self._stacks and self.apart(self.at(g), q) <= far]
                if not near:
                    break
                q = near[0]
                old = {u['index'] for u in self.units}
                r = self.act('key', key='k', unit=g['index'])
                new = [u for u in self.units if u['index'] not in old]
                if not new:
                    break
                s, there = new[0], self.at(g)
                n += 1
                while self.apart(there, q) > 1:
                    step = min((x for x in self.around(there) if x not in self._foes), key=lambda x: self.apart(x, q))
                    r = self.act('move', unit=s['index'], to=list(step))
                    if not r.get('ok'):
                        self.say('  shell stuck', there, step, r.get('error'))
                        break
                    there = step
                r = self.act('move', unit=s['index'], to=list(q))
                w += bool(r.get('won'))
                self.look()
                if stop and stop():
                    return n, w
        if n:
            self.say(f'  shots: {n}, {w} killed')
        return n, w

    def march(self, units, goal, wait=False):
        self.blocked = set()
        """As far as they come today; the strongest shield first, so that nobody stands alone at the end of the day."""
        self.eyes()
        for u in sorted(units, key=lambda u: -(self.kind(u)['defense'] or 0)):
            u = self.unit(u['index'])
            if not u or u['moves_left'] <= 0 or self.at(u) == goal:
                continue
            self.toward(u, goal)

    def toward(self, u, goal):
        for _ in range(3):
            field, back = self.reach(u, 10 ** 6)
            if goal in field:
                aim = goal
            else:
                aim = min(field, key=lambda p: (self.crow(p, goal), field[p]))
            if aim == self.at(u):
                return u
            before = self.at(u)
            u = self.walk(u, self.path(back, before, aim))
            self.eyes()
            if not u or u['moves_left'] <= 0 or self.at(u) in (aim, before):
                return u
        return u

    def recruit(self, most=99, keep=0):
        got = 0
        for c in [u for u in self.units if u['name'] == 'Centurion']:
            while got < most and self.state['civ']['gold'] - 250 >= keep:
                c = self.unit(c['index'])
                if not c or c['moves_left'] <= 0 or self.ground(self.at(c))['name'] != 'Village' or self.at(c)[0] >= 140 and self.at(c)[1] < 58:
                    break
                old, gold = len(self.units), self.state['civ']['gold']
                self.act('key', key='k', unit=c['index'])
                if len(self.units) == old:
                    break
                got += 1
        if got:
            self.say(f"  recruited {got}: {self.units[-1]['name']}, gold {self.state['civ']['gold']}")
        return got

    def rest(self):
        for u in list(self.units):
            u = self.unit(u['index'])
            if u and u['moves_left'] > 0 and self.kind(u)['domain'] == LAND and self.kind(u)['defense'] and u['orders'] not in (1, 2):
                self.act('fortify', unit=u['index'])

    def day(self, note=True):
        t = self.state['turn']
        self.rest()
        self.blocked = set()
        self.end_turn()
        out = self.said + [f"  > {(m.get('text') or json.dumps(m))}".replace('\n', ' ')[:230] for m in self.messages if 'GAME' not in str(m)]
        self.said, self.messages = [], []
        s = self.state
        out.append(f"== turn {s['turn']} {s['date']} gold {s['civ']['gold']} cities {len(self.cities)} units {len(self.units)} points {self.points()}")
        self.eyes()
        return '\n'.join(out)

    def points(self):
        o = self.objectives()
        return sum(o.get(self.at(c), 0) for c in self.cities)

    LET = "b_.fh*=^mD~rg@pV"

    def map(self, x, y, r=8):
        self.eyes()
        ours = {}
        for u in self.units:
            ours.setdefault(self.at(u), []).append(u)
        cs = {self.at(c) for c in self.cities}
        out = ['     ' + ''.join(f'{i:<4}' for i in range(x - 2 * r, x + 2 * r + 1, 2))]
        for row in range(y - r, y + r + 1):
            line = f'{row:>4} '
            for col in range(x - 2 * r, x + 2 * r + 1, 1):
                if (col + row) % 2:
                    continue
                q = (col, row)
                t = self.LET[self.terrain(q)] if q in self.squares else ' '
                if (x - 2 * r + row) % 2 and col == x - 2 * r + 1:
                    line += '  '
                m = ''
                if q in cs:
                    m = '@%d' % len(ours.get(q, ()))
                elif q in ours:
                    m = '+%d' % len(ours[q])
                elif q in self._hers:
                    m = '#%d' % len(self._stacks.get(q, ()))
                elif q in self._stacks:
                    m = ('!' if q in self._war else '?') + str(len(self._stacks[q]))
                line += f'{t}{m:<3}'
            out.append(line)
        return '\n'.join(out)

    def foes(self, x, y, r=8):
        self.eyes()
        out = []
        for q, l in sorted(self._stacks.items()):
            if self.crow(q, (x, y)) <= r:
                c = {}
                for f in l:
                    c[f['name']] = c.get(f['name'], 0) + 1
                out.append(f"{q}{'*' if q in self._hers else ''}{self.ground(q)['name'] if q in self.squares else ''} {c} hp {min(f['hp'] for f in l)}")
        return '\n'.join(out)

    def men(self, x=None, y=None, r=300):
        at = {}
        for u in self.units:
            if x is None or self.crow(self.at(u), (x, y)) <= r:
                at.setdefault(self.at(u), []).append(f"{u['name']}#{u['index']}:{u['hp']}/{u['moves_left'] / self.parts:.1f}{'*' if u['veteran'] else ''}")
        return '\n'.join(f"{q} {self.ground(q)['name'] if q in self.squares else ''} {', '.join(l)}" for q, l in sorted(at.items()))

    def storm(self, q, least=0.55, sure=0.9, among=None, guns=True):
        """Shoot, hit, walk in. Says what is left."""
        self.eyes()
        if q not in self._stacks:
            self.peek(q, among)
        if guns:
            self.shoot([q], among)
        self.hunt(least, sure, among, targets=[q], city=True)
        self.eyes()
        self.wear(q, among)
        self.eyes()
        if q in self._stacks:
            self.say(f"  {q} holds: {[(f['name'], f['hp']) for f in self._stacks[q]]}")
            return False
        return self.enter(q, among)

    def enter(self, q, among=None):
        self.eyes()
        for u in sorted(self.units, key=lambda u: (u['name'] not in FODDER, -self.kind(u)['defense'])):
            if among is not None and u['index'] not in among or not self.kind(u)['attack'] or self.kind(u)['domain'] != LAND or u['moves_left'] <= 0:
                continue
            if self.crow(self.at(u), q) > 12:
                continue
            field, back = self.reach(u)
            spot = min((r for r in self.around(q) if r in field and r not in self._foes), key=lambda r: field[r], default=None)
            if spot is None:
                continue
            i = u['index']
            if spot != self.at(u):
                u = self.walk(u, self.path(back, self.at(u), spot))
            if not u or self.at(u) != spot or u['moves_left'] <= 0:
                continue
            r = self.act('move', unit=i, to=list(q))
            self.look(); self.eyes()
            self.say(f"  {u['name']} into {q}: {r.get('error') or r.get('outcome')}")
            if self.city_at(q):
                return True
        return False

    def home(self, bases, among=None):
        """Everybody in the open to a base he reaches today; who cannot, to the best guarded place on his way."""
        self.eyes()
        left = []
        for u in sorted(self.units, key=lambda u: -(self.kind(u)['defense'] or 0)):
            u = self.unit(u['index'])
            if not u or among is not None and u['index'] not in among or self.kind(u)['domain'] != LAND or self.at(u) in bases or u['moves_left'] <= 0 or u['name'] == 'Citizens':
                continue
            field, back = self.reach(u)
            can = [b for b in bases if b in field]
            if can:
                b = min(can, key=lambda b: field[b])
                v = self.walk(u, self.path(back, self.at(u), b))
                self.eyes()
                if v and self.at(v) == b:
                    continue
            left.append(u['index'])
        for i in left:
            u = self.unit(i)
            if not u or u['moves_left'] <= 0:
                continue
            u = self.toward(u, min(bases, key=lambda b: self.crow(b, self.at(u))))
        # who is still outside stands together
        self.eyes()
        out = [self.unit(i) for i in left if self.unit(i) and self.at(self.unit(i)) not in bases]
        for u in out:
            u = self.unit(u['index'])
            if not u or u['moves_left'] <= 0:
                continue
            field, _ = self.reach(u)
            best = max((q for q in field if q in self._ours), key=lambda q: max((self.kind(x)['defense'] * x['hp'] * (self.ground(q)['defense'] or 2) for x in self.here(q)), default=0) - 5 * field[q], default=None)
            if best and best != self.at(u):
                self.toward(u, best)

    # Hosts: an army with a goal; it goes as one, stands on good ground at night, and storms when it is there.

    def hosts(self):
        return self.__dict__.setdefault('_hosts', {})

    def host(self, name):
        ids = self.hosts().setdefault(name, {'men': set(), 'goals': []})
        ids['men'] = {i for i in ids['men'] if self.unit(i)}
        return ids

    def ground_for(self, q):
        return self.ground(q)['defense'] or 2

    def advance(self, ids, goal):
        """Hop by hop: each step shows more of the land."""
        q, been = None, set()
        for _ in range(14):
            r = self.hop(ids, goal, q, been)
            if r is None or r == q:
                w, l = self.hunt(0.85, 0.95, among=ids, rounds=12)
                if not w:
                    break
                been = set()
                r = self.hop(ids, goal, None, been)
            been.add(r)
            if r in self.around(goal):
                break
            q = r
        return q

    def hop(self, ids, goal, last=None, been=()):
        """All to one square, as near to the goal as the slowest comes today, on good ground if there is any."""
        self.eyes()
        us = [self.unit(i) for i in ids if self.unit(i)]
        if not us:
            return None
        slow = {**us[0], 'type': 66}
        self.unknown = 16
        far, _ = self.reach(slow, 10 ** 6, goal)
        self.unknown = 48
        fields = {u['index']: self.reach(u)[0] for u in us}
        count = {}
        for f in fields.values():
            for q in f:
                count[q] = count.get(q, 0) + 1
        need = 0.8 * len(us)
        def score(q):
            d = self.ground_for(q)
            inside = 60 if self.city_at(q) else 0
            if q == goal:
                return -1000
            return far.get(q, 10 ** 5) - self.parts * 0.2 * min(d, 4) - 40 * count[q] / len(us)
        good = [q for q, n in count.items() if n >= need and q not in self._hers and (q in far or q == goal)]
        if not good:
            q = self.at(max(us, key=lambda u: sum(self.at(v) == self.at(u) for v in us)))
        else:
            q = min(good, key=score)
            now = self.at(max(us, key=lambda u: sum(self.at(v) == self.at(u) for v in us)))
            if q != goal and now in far and far.get(q, 10 ** 5) > far[now] - 1:
                q = now
            if q in been:
                return None
            if last and far.get(q, 10 ** 5) > far.get(last, 10 ** 5) - 1:
                return None
        for u in sorted(us, key=lambda u: -(self.kind(u)['defense'] * u['hp'])):
            u = self.unit(u['index'])
            if u and self.at(u) != q and u['moves_left'] > 0:
                self.toward(u, q)
        self.say(f"  {len(us)} men to {q} {self.ground(q)['name']} for {goal}, {far.get(q, 0) / self.parts:.0f} moves off")
        return q

    def ready(self, ids, goal):
        """How many of the host can strike at the goal today."""
        self.eyes()
        n = 0
        for i in ids:
            u = self.unit(i)
            if u and self.kind(u)['attack'] and u['hp'] > 0.4 * u['hp_most'] and self.crow(self.at(u), goal) <= 14:
                f, _ = self.reach(u)
                n += any(q in f and u['moves_left'] - f[q] >= self.parts for q in self.around(goal))
        return n

    def campaign(self, name, least=0.55, sure=0.93, force=6):
        h = self.host(name)
        while h['goals'] and self.city_at(h['goals'][0]):
            h['goals'].pop(0)
        if not h['men']:
            return
        if not h['goals']:
            return
        goal = h['goals'][0]
        can = self.ready(h['men'], goal)
        fighters = sum(1 for i in h['men'] if self.kind(self.unit(i))['attack'])
        if can >= min(force, 0.7 * fighters):
            c = self.foreign_city_at(goal)
            if c and c['owner'] in self.peaceful():
                self.quarry = frozenset({c['owner']})
                self.war_on(goal, h['men'])
            self.look()
            if self.storm(goal, least, sure, h['men']):
                self.say(f"  *** TAKEN {goal}")
                self.eyes()
                for i in sorted(h['men'], key=lambda i: -self.kind(self.unit(i))['defense'] if self.unit(i) else 0):
                    if self.unit(i) and self.unit(i)['moves_left'] > 0:
                        self.toward(self.unit(i), goal)
                h['goals'].pop(0)
                return True
            stay = self.advance(h['men'], goal)
        else:
            self.advance(h['men'], goal)
        return False

    def war_on(self, goal, ids):
        """The first blow against a tribe at peace: the yes to the breach."""
        for i in ids:
            u = self.unit(i)
            if not u or not self.kind(u)['attack']:
                continue
            f, back = self.reach(u)
            spot = min((q for q in self.around(goal) if q in f), key=lambda q: f[q], default=None)
            if spot is None or u['moves_left'] - f[spot] < self.parts or self.worst(u, goal, u['moves_left'] - f[spot]) < 0.6:
                continue
            u = self.walk(u, self.path(back, self.at(u), spot)) if spot != self.at(u) else u
            if u and self.at(u) == spot:
                r = self.act('move', unit=i, to=list(goal), sure=True)
                self.say('  war!', r.get('error') or r.get('outcome'))
                self.look()
                return

    def loot(self, want=46):
        """Plunder standing in a city is turned into what is built there, up to its price."""
        for c in list(self.cities):
            stock = [u for u in self.here(self.at(c), 0) if u['name'] == 'Plunder']
            if not stock:
                continue
            c = self.city_at(self.at(c))
            towers = sum(u['type'] == 9 for u in self.units)
            want = 71 if 71 in c['can_build']['units'] else 9 if 9 in c['can_build']['units'] and towers < 5 else 46
            if want in c['can_build']['units'] and c['shield_box'] + 200 * len(stock) >= self.kinds[want]['cost'] * 10 - 60:
                self.act('build', city=c['index'], unit_type=want)
                self.look()
                for u in stock:
                    c = self.city_at(self.at(c))
                    if c['shield_box'] >= self.kinds[want]['cost'] * 10:
                        break
                    self.act('disband', unit=u['index']); self.look()
                self.say(f"  {c['name']}: {self.kinds[want]['name']} {self.city_at(self.at(c))['shield_box']}")

    def purse(self, keep=150, dear=260):
        """What is nearly done is bought; new towns get a Forced March, then auxiliaries."""
        for c in list(self.cities):
            b, can = c['building'], c['can_build']
            if 32 in can['improvements'] and c['shield_box'] < 60:
                self.act('build', city=c['index'], improvement=32)
            elif b and b['name'] not in ('Roman Auxilia', 'Centurion', 'Scorpio', 'Forced March', 'Onager', 'Siege Tower', 'Siege Engineer Workshop', 'Detachment') and 66 in can['units']:
                self.act('build', city=c['index'], unit_type=66)
            elif not b and 66 in can['units']:
                self.act('build', city=c['index'], unit_type=66)
            if b and b['name'] == 'Roman Auxilia' and c['support'] >= 7 and 39 in can['improvements']:
                self.act('build', city=c['index'], improvement=39)  # it feeds enough soldiers: money instead
        for c in sorted(self.cities, key=lambda c: c['price'] or 10 ** 6):
            if c['price'] and c['price'] <= dear and self.state['civ']['gold'] - c['price'] >= keep and c['building']['name'] in ('Roman Auxilia', 'Forced March', 'Centurion', 'Scorpio'):
                self.act('buy', city=c['index'])

    def administer(self):
        """Caesar in a town of northern Italy in winter: 2,000 a time."""
        while True:
            c = next((u for u in self.units if u['name'] == 'Julius Caesar'), None)
            if not c or c['moves_left'] <= 0 or self.at(c)[0] < 196 or not self.city_at(self.at(c)):
                break
            before = self.state['civ']['gold']
            self.act('key', key='k', unit=c['index'])
            if self.state['civ']['gold'] <= before:
                break
        self.say(f"  the treasury: {self.state['civ']['gold']}")

    def standard(self, bases, among, least=.75, sure=.95, keep=150, dear=260):
        """The house of a day: money, recruits, loot, the enemies near the bases; then home."""
        self.administer(); self.recruit(keep=keep); self.loot(); self.purse(keep, dear)
        self.hunt(least, sure, among=among, leash=bases)
        self.home(bases, among)

    def airlift(self, i, city):
        c = self.city_at(city)
        r = self.act('airlift', unit=i, to_city=c['index'])
        if not r.get('ok'):
            self.say('  no airlift', i, city, r.get('error'))
        self.look()
        return r.get('ok')

    def peek(self, q, among=None):
        """The best shield goes beside the place to see who is in it."""
        best = None
        for u in self.units:
            if among is not None and u['index'] not in among or self.kind(u)['domain'] != LAND or u['moves_left'] <= 0 or self.crow(self.at(u), q) > 14:
                continue
            f, back = self.reach(u)
            for r in self.around(q):
                if r in f and r not in self._foes:
                    s = self.kind(u)['defense'] * u['hp'] * self.ground_for(r) - f[r] * 2
                    if best is None or s > best[0]:
                        best = (s, u, r, back)
        if best and best[2] != self.at(best[1]):
            self.walk(best[1], self.path(best[3], self.at(best[1]), best[2]))
            self.look()
        self.eyes()

    def guards(self, least=2, special={}):
        """Who stays in the towns whatever happens."""
        out = set()
        for c in self.cities:
            q = self.at(c)
            n = special.get(q, least)
            men = [u for u in self.here(q, 0) if u['name'] in FODDER and 'Cavalry' not in u['name']]
            men.sort(key=lambda u: (-self.kind(u)['defense'], -u['hp']))
            out |= {u['index'] for u in men[:n]}
        return out

    def wear(self, q, among=None, price=4):
        """Cheap soldiers one after another, where there are many of them for each defender."""
        spent = 0
        while True:
            self.eyes()
            foes = self._stacks.get(q)
            if not foes or q not in self._war:
                break
            c = []
            for u in self.units:
                if among is not None and u['index'] not in among or u['name'] not in FODDER or not self.kind(u)['attack'] or u['moves_left'] < self.parts or u['hp'] < 8 or self.crow(self.at(u), q) > 12:
                    continue
                f, back = self.reach(u)
                spot = min((r for r in self.around(q) if r in f and r not in self._foes and u['moves_left'] - f[r] >= self.parts), key=lambda r: f[r], default=None)
                if spot is not None:
                    c.append((self.worst(u, q, u['moves_left'] - f[spot]), u['hp'], u['index'], spot, back))
            need = price * sum(f['hp'] / 20 for f in foes if self.kind(f)['domain'] == 0)
            if not c or len(c) < need:
                break
            o, _, i, spot, back = max(c, key=lambda x: x[:3])
            u = self.unit(i)
            if spot != self.at(u):
                u = self.walk(u, self.path(back, self.at(u), spot))
            if not u or self.at(u) != spot:
                self.look()
                spent += 1
                if spent > 40:
                    break
                continue
            r = self.act('move', unit=i, to=list(q))
            spent += 1
            if not r.get('ok') or spent > 40:
                break
        if spent:
            self.say(f'  wearing {q} down: {spent} attacks')

    def camp(self, ids):
        """Engineers put defenses under the main body for the night: from grassland in one day."""
        at = {}
        for i in ids:
            u = self.unit(i)
            if u:
                at.setdefault(self.at(u), []).append(u)
        if not at:
            return
        q = max(at, key=lambda q: len(at[q]))
        if self.city_at(q) or self.terrain(q) != 2:
            return
        for u in at[q]:
            if u['name'] == 'Detachment' and u['moves_left'] > 0:
                r = self.act('mine', unit=u['index'])
                self.look()
                if self.terrain(q) == 5:
                    self.say(f'  camp at {q}')
                    return
                if not r.get('ok'):
                    self.say('  no camp', q, r.get('error'))
                    return

    def drive(self, ids, goal, least=0.75, sure=0.93):
        """Along the cheapest way as if nobody stood there: who does is beaten first, then all go on together."""
        stop, unknown = None, 16
        for _ in range(30):
            self.eyes()
            stirred, self.blocked = len(self.state['seen_units']), set()
            self.eyes()
            us = [self.unit(i) for i in ids if self.unit(i)]
            if not us:
                return
            main = max({self.at(u) for u in us}, key=lambda q: sum(self.at(u) == q for u in us))
            if main in self.around(goal):
                stop = main
                break
            self.ghost, self.unknown = True, unknown
            f, back = self.reach({**us[0], 'type': 66}, 10 ** 6, main)
            self.ghost, self.unknown = False, 48
            if goal not in f and not any(q in f for q in self.around(goal)):
                self.say('  no way from', main, 'to', goal)
                break
            end = goal if goal in f else min((q for q in self.around(goal) if q in f), key=lambda q: f[q])
            way = self.path(back, main, end)
            if way and way[-1] == goal:
                way.pop()
            ahead = [main] + way[:9]
            near = {r for q in ahead for r in [q] + self.around(q)}
            for q in ahead:
                for r in [q] + self.around(q):
                    if r in self._stacks and r not in self._war and r not in self._hers:
                        self.first_blow(r, ids)
            blockers = [q for q in self._war if q in near and q not in self._hers]
            if blockers:
                self.hunt(least, sure, among=ids, targets=blockers, rounds=14)
                self.eyes()
                if any(q in self._war and q in self._stacks for q in blockers if q in ahead):
                    self.wear(next(q for q in blockers if q in ahead and q in self._stacks), ids, price=2)
                self.eyes()
            us = [self.unit(i) for i in ids if self.unit(i)]
            us = [u for u in us if self.crow(self.at(u), main) <= 8]
            fields = [self.reach(u)[0] for u in us]
            best = None
            for k, q in enumerate(way):
                if q in self._foes or self.terrain(q) is None:
                    break
                n = sum(q in g and g[q] <= 1.4 * f[q] + 12 for g in fields)
                if n >= 0.6 * len(us):
                    best = (k, q)
            if not best:
                if len(self.state['seen_units']) != stirred:
                    continue
                able = sum(1 for u in us if u['name'] in FODDER and u['moves_left'] >= self.parts)
                forts = [q for q in blockers if q in self._stacks and q in self._war and able >= (14 if any(f['name'] in ('Outpost', 'Oppidum') for f in self._stacks[q]) else 6)]
                if forts:
                    q = min(forts, key=lambda q: self.crow(q, main))
                    self.wear(q, ids, price=0.5)
                    self.look(); self.eyes()
                    if q in self._stacks:
                        self.hunt(0.6, 0.88, among=ids, targets=[q])
                        self.eyes()
                    if q not in self._stacks:
                        self.say(f'   the way past {q} is free')
                        continue
                break
            stop = best[1]
            self.say(f"   on to {stop}, {f[stop] / self.parts:.1f} moves; {len(blockers)} in the way")
            for u in sorted(us, key=lambda u: -(self.kind(u)['defense'] * u['hp'])):
                v = self.unit(u['index'])
                if not v or self.at(v) == stop or v['moves_left'] <= 0:
                    continue
                g, back = self.reach(v)
                if stop not in g or g[stop] > 1.4 * f[stop] + 12:
                    continue
                v = self.walk(v, self.path(back, self.at(v), stop))
                self.eyes()
                if v and self.at(v) != stop:
                    break  # somebody has shown himself: think again
        self.say(f'  drive to {goal}: {sum(1 for i in ids if self.unit(i) and self.at(self.unit(i)) == stop)} of {len(ids)} at {stop}')
        return stop

    def first_blow(self, q, ids):
        """War on whoever bars the road in peace: the best odds strike, with the yes to the breach."""
        self.eyes()
        if q not in self._stacks or q in self._war:
            return
        c = []
        for i in ids:
            u = self.unit(i)
            if u and self.kind(u)['attack'] and u['hp'] >= 0.6 * u['hp_most'] and self.crow(self.at(u), q) < 14:
                f, b = self.reach(u)
                s = min((r for r in self.around(q) if r in f and u['moves_left'] - f[r] >= self.parts), key=lambda r: f[r], default=None)
                if s:
                    o = self.worst(u, q, u['moves_left'] - f[s])
                    c.append((round(o, 2) if o < 0.93 or self.worth(u) < 100 else 0.99, -f[s], i, s, b))
        many = sum(1 for i in ids if self.unit(i) and self.unit(i)['name'] in FODDER) >= 14
        if not c or max(c, key=lambda x: x[:3])[0] < 0.6 and not many:
            return
        if max(c, key=lambda x: x[:3])[0] < 0.6:  # one cheap man brings the war, the others wear them down
            c = [x for x in c if self.unit(x[2])['name'] in FODDER] or c
        o, _, i, s, b = max(c, key=lambda x: x[:3])
        u = self.unit(i)
        if s != self.at(u):
            u = self.walk(u, self.path(b, self.at(u), s))
        if u and self.at(u) == s:
            who = self._stacks[q][0]
            r = self.act('move', unit=i, to=list(q), sure=True)
            self.look()
            self.eyes()
            self.say(f"  first blow at {who['name']} {q}: {r.get('outcome') or r.get('error')}")
