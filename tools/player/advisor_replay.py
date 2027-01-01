"""Audit an existing record. Only seat.replay issues its recorded orders."""
import json
import sys

from advisor import Memory, View, query
from seat import replay


def audit(path, anyway=False):
    with open(path) as f:
        record = json.load(f)
    if any(o.get('action') in ('save','load','state') for o in record['orders']):
        raise ValueError('only stock play records are supported')
    memory = Memory()
    turns = {}
    seen, active = 0, None

    def observe(seat, order=None, result=None):
        nonlocal seen, active
        active = seat
        if seat.over:
            return
        p = View(seat)
        action = (result or {}).get('action')
        memory.observe(p, action, order, result, seat.messages[seen:])
        seen = len(seat.messages)
        t = p.state['turn']
        if t not in turns or action in ('move', 'goto', 'incite', 'buy', 'sell', 'build'):
            turns[t] = dict(report=query(p, memory, 'report'), guards=query(p, memory, 'garrisons'),
                            exposed=query(p, memory, 'exposed'), visible=p.state['seen_units'],
                            stalled_envoys=[u['index'] for u in query(p, memory, 'diplomats')
                                            if memory.stalls.get(u['index'], 0) >= 2])

    try:
        seat = replay(path, observe, initial=observe, anyway=anyway)
    finally:
        if active:
            active.close()
    return dict(seed=seat.start['seed'], board_verified=bool(record.get('board')), settings=seat.settings(), ending=seat.over,
                turns=turns, events=memory.events)


if __name__ == '__main__':
    print(json.dumps(audit(*[a for a in sys.argv[1:] if a != '--anyway'], anyway='--anyway' in sys.argv)))
