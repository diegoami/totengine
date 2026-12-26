"""Paired, resumable human-seat MCP runs. See docs/agent-batch.md."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import time
import threading
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from itertools import product

ROOT = Path(__file__).resolve().parents[1]
clock = time.monotonic
WALKTHROUGH = Path(__file__).with_name('lab_agent_walkthrough.html')


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(path, obj):
    tmp = path.with_suffix('.tmp')
    tmp.write_text(json.dumps(obj, indent=2, sort_keys=True) + '\n')
    tmp.replace(path)


class Client:
    def __init__(self, process):
        self.p = process
        self.serial = 0
        self.rpc('initialize', dict(protocolVersion='2024-11-05', capabilities={},
                                    clientInfo=dict(name='agent-batch', version='1')))
        self.send(dict(jsonrpc='2.0', method='notifications/initialized'))

    def send(self, msg):
        self.p.stdin.write(json.dumps(msg) + '\n')
        self.p.stdin.flush()

    def rpc(self, method, params):
        self.serial += 1
        self.send(dict(jsonrpc='2.0', id=self.serial, method=method, params=params))
        msg = json.loads(self.p.stdout.readline())
        if 'error' in msg or msg.get('id') != self.serial:
            raise ValueError(msg)
        return msg['result']

    def call(self, tool, **args):
        result = self.rpc('tools/call', dict(name='agent_' + tool, arguments=args))
        text = result['content'][-1]['text']
        if result.get('isError'):
            raise ValueError(text)
        return text if tool == 'checkpoint' else json.loads(text)


def decision(d, number):
    kind = d['type']
    if kind == 'research':
        return dict(type='research', decision=d['decision'], advance=d['available'][0]['advance'])
    if kind == 'founding':
        return dict(type='name_city', decision=d['decision'], name=f'Town {number}')
    if kind == 'government':
        return dict(type='government', decision=d['decision'], government=d['eligible'][0])
    if kind == 'rates':
        return dict(type='review_rates', decision=d['decision'],
                    science=d['opening']['science'], tax=d['opening']['tax'])
    raise ValueError('unsupported decision ' + kind)


def orders(view, policy, seed):
    cities = view['cities']
    units = view['units']
    if not cities and units:
        yield dict(type='found', unit=units[0]['unit'])
        return
    for c in cities:
        # Only switch at zero shields, and only to a defender we recognize.
        defender = next((x for x in c['production_choices']
                         if x['name'].lower() in ('guards', 'warriors', 'phalanx')), None)
        if defender and c['building'] != defender and not c['shield_box']:
            yield dict(type='production', city=c['city'], item=defender['item'])
    if policy == 'hold':
        return
    # Keep one defender at home. Move other units towards known cities or explore.
    guards = {(c['x'], c['y']) for c in cities}
    width, height = view['map']['width'], view['map']['height']
    offsets = [(2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2), (1, -1)]
    for u in units:
        if not u['moves_left']:
            continue
        x, y = u['x'], u['y']
        if (x, y) in guards:
            guards.remove((x, y))
            continue
        ref = u['unit']
        def dist(c):
            dx = abs(c['x'] - x)
            return min(dx, width - dx) + abs(c['y'] - y)
        target = min(view['known_foreign_cities'], key=dist, default=None)
        start = (seed + ref['id'] * 3 + view['turn'] // 5) % 8
        moves = [((x + dx) % width, y + dy) for dx, dy in offsets[start:] + offsets[:start]
                 if 0 <= y + dy < height]
        if target:
            def distance(pos):
                dx = abs(target['x'] - pos[0])
                return min(dx, width - dx) + abs(target['y'] - pos[1])
            moves.sort(key=distance)
            if distance(moves[0]) == 0 and target.get('city'):
                yield dict(type='occupy', unit=ref, city=target['city'], sure=True)
        if moves:
            yield dict(type='move', unit=ref, to=moves[0], sure=True)


def visible_frame(client, view):
    width, height = view['map']['width'], view['map']['height']
    tiles = []
    for top in range(0, height, 21):
        for left in range(0, width, 41):
            region = client.call('map', game=1, x=min(left + 20, width - 1),
                                 y=min(top + 10, height - 1), radius=10)
            tiles.extend(tile[:3] for tile in region['tiles'] if tile[0] >= left and tile[1] >= top)
    return dict(turn=view['turn'], tiles=tiles, gold=view['treasury'],
                government=view['government'], research=view['research']['target'],
                advances=len(view['known_advances']),
                cities=[[c['x'], c['y'], c['name'], 1] for c in view['cities']] +
                       [[c['x'], c['y'], c['name'], c['owner']] for c in view['known_foreign_cities']],
                units=[[u['x'], u['y'], 1] for u in view['units']] +
                      [[u['x'], u['y'], u['owner']] for u in view['visible_foreign_units']])


def write_walkthrough(folder, view, frames, actions, summary, manifest):
    data = dict(map=view['map'], seat=view['civ'], frames=list(frames.values()), actions=actions,
                outcome='Conquest victory' if summary['win'] else summary['stop'],
                ending=summary['ending'], policy=summary['policy'], seed=summary['seed'],
                difficulty=manifest['level'], attempts=len(manifest['seeds']) * len(manifest['policies']),
                opponents=manifest['opponents'], binary=manifest['binary'], rules=manifest['rules'],
                revision=manifest.get('engine_revision'), recording=summary['sha256'])
    payload = json.dumps(data, separators=(',', ':')).replace('</', '<\\/')
    output = folder / 'index.html'
    output.write_text(WALKTHROUGH.read_text(encoding='utf-8').replace('__DATA__', payload), encoding='utf-8')
    return digest(output)


def play(client, opts, seed, policy, folder, manifest):
    start = clock()
    v = client.call('start', rules=str(opts.rules), agent='lab-v1-' + policy,
                    seed=seed, width=opts.width, height=opts.height, civs=opts.civs,
                    difficulty=opts.level, civ=1, opponents='builtin-1')
    start_turn = v['turn']
    serial = 0
    ticks = {}
    attempted = set()
    frames, actions = {}, {}
    view_seconds = 0
    error = None
    with (folder / 'orders.jsonl').open('w') as log:
        while v['phase'] == 'your-turn' and v['turn'] - start_turn < opts.rounds:
            if clock() - start > opts.timeout:
                error = 'timeout'
                break
            if serial > (opts.rounds + 1) * 202:
                error = 'stalled'
                break
            if opts.walkthrough and v['turn'] not in frames:
                capture = clock()
                frames[v['turn']] = visible_frame(client, v)
                view_seconds += clock() - capture
            try:
                if v['decision']:
                    cmd = decision(v['decision'], serial)
                elif v.get('production_context_city'):
                    cmd = dict(type='close_production', city=v['production_context_city'])
                else:
                    cmd = dict(type='end_turn')
                    if v['actions_left']:
                        for candidate in orders(v, policy, seed):
                            key = json.dumps(candidate, sort_keys=True)
                            if key not in attempted:
                                attempted.add(key)
                                cmd = candidate
                                break
                serial += 1
                try:
                    reply = client.call('submit', game=1, revision=v['revision'],
                                        request_id=serial, command=cmd)
                except ValueError as exc:
                    if cmd['type'] not in ('move', 'occupy', 'found', 'production') or not str(exc).startswith('rejected:'):
                        raise
                    reply = dict(accepted=False, result=str(exc), turn=v['turn'])
                print(json.dumps(dict(turn=v['turn'], command=cmd, accepted=reply['accepted'],
                                      result=reply.get('result'))), file=log)
                if opts.walkthrough and reply['accepted']:
                    counts = actions.setdefault(v['turn'], Counter())
                    counts[cmd['type']] += 1
                if not reply['accepted'] and (v['decision'] or cmd['type'] in ('end_turn', 'close_production')):
                    raise ValueError(str(reply['result']))
                if reply['turn'] != v['turn']:
                    attempted.clear()
                    elapsed = reply['turn'] - start_turn
                    if elapsed in (10, 100, 250):
                        ticks[str(elapsed)] = clock() - start
                v = client.call('view', game=1)
            except ValueError as exc:
                error = str(exc)
                break
    if opts.walkthrough and error is None:
        capture = clock()
        frames[v['turn']] = visible_frame(client, v)
        view_seconds += clock() - capture
    played = clock()
    report = client.call('report', game=1)
    rec = folder / 'game.totrec'
    rec.write_text(client.call('checkpoint', game=1, format='recording'))
    exported = clock()
    subprocess.run([opts.exe, 'record', 'verify', rec, opts.rules],
                   check=True, stdout=subprocess.DEVNULL, timeout=opts.timeout)
    ending = report['history'][-1].get('ending') or {}
    stop = error or ending.get('cause') or ('round-limit' if v['phase'] == 'your-turn' else v['phase'])
    summary = dict(seed=seed, policy=policy, rounds=v['turn'] - start_turn, stop=stop,
                win=not error and ending.get('cause') == 'conquest' and ending.get('civ') == 1,
                ending=ending, error=error, commands=report['commands'], play_s=played-start,
                checkpoints_s=ticks, export_s=exported-played, verify_s=clock()-exported,
                verified=True, recording_bytes=rec.stat().st_size, sha256=digest(rec))
    if opts.walkthrough and error is None:
        started = clock()
        summary['walkthrough_sha256'] = write_walkthrough(folder, v, frames, actions, summary, manifest)
        summary['walkthrough_s'] = clock() - started
        summary['walkthrough_capture_s'] = view_seconds
    return summary


def run_job(opts, manifest, out, job):
    seed, policy = job
    dest = out / f'{seed}-{policy}'
    if not dest.exists():
        folder = Path(tempfile.mkdtemp(dir=out, prefix='.partial-'))
        with subprocess.Popen([opts.exe, 'mcp', '--root', opts.rules.parent],
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as process:
            expired = threading.Event()

            def stop():
                expired.set()
                process.kill()

            timer = threading.Timer(opts.timeout, stop)
            timer.start()
            try:
                row = play(Client(process), opts, seed, policy, folder, manifest)
                if expired.is_set():
                    raise TimeoutError('job timeout')
            except (ValueError, OSError, subprocess.SubprocessError) as exc:
                reason = 'timeout' if expired.is_set() or isinstance(exc, subprocess.TimeoutExpired) else 'error'
                row = dict(seed=seed, policy=policy, rounds=None, stop=reason,
                           win=False, verified=False, error=str(exc), play_s=0)
            finally:
                timer.cancel()
                timer.join()
                process.terminate()
        write(folder / 'summary.json', row)
        folder.rename(dest)
    row = json.loads((dest / 'summary.json').read_text())
    if row['verified'] and digest(dest / 'game.totrec') != row['sha256']:
        raise ValueError('recording changed')
    if 'walkthrough_sha256' in row and digest(dest / 'index.html') != row['walkthrough_sha256']:
        raise ValueError('walkthrough changed')
    return row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('out', type=Path)
    parser.add_argument('--exe', type=Path, default=ROOT / 'target/release/totctl')
    parser.add_argument('--engine-revision', help='commit used to build the supplied engine')
    parser.add_argument('--rules', type=Path)
    parser.add_argument('--walkthrough', action='store_true', help='save an offline player-view walkthrough')
    parser.add_argument('--seeds', type=int, nargs='+', default=[3, 7, 11])
    parser.add_argument('--policies', nargs='+', choices=['hold', 'advance'], default=['hold', 'advance'])
    parser.add_argument('--workers', type=int, default=1, choices=range(1, 33), metavar='1–32')
    for name, default in [('rounds', 100), ('width', 80), ('height', 50), ('civs', 5), ('level', 2), ('timeout', 600)]:
        parser.add_argument('--' + name, type=int, default=default)
    opts = parser.parse_args()
    if opts.timeout <= 0 or opts.rounds < 0 or len(set(opts.seeds)) != len(opts.seeds) or len(set(opts.policies)) != len(opts.policies):
        parser.error('invalid bounds or repeated jobs')
    out = opts.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    if opts.rules is None:
        fixtures = ROOT / 'crates/engine/tests/fixtures'
        content = b'\n'.join((fixtures / name).read_bytes() for name in ('campaign-rules.txt', 'builtin-settings.txt'))
        opts.rules = out / 'authored-rules.txt'
        if not opts.rules.exists():
            opts.rules.write_bytes(content)
        if opts.rules.read_bytes() != content:
            parser.error('authored rules changed')
    opts.rules = opts.rules.resolve()
    manifest = {k: v for k, v in vars(opts).items() if not isinstance(v, Path) and k != 'workers'}
    manifest.update(binary=digest(opts.exe), rules=digest(opts.rules), runner=digest(Path(__file__)),
                    seat=1, opponents='builtin-1')
    if opts.walkthrough:
        manifest['walkthrough_template'] = digest(WALKTHROUGH)
    meta = out / 'manifest.json'
    if meta.exists() and json.loads(meta.read_text()) != manifest:
        parser.error('configuration changed, use a fresh directory')
    write(meta, manifest)
    rows = []
    with ThreadPoolExecutor(max_workers=opts.workers) as pool:
        for row in pool.map(lambda job: run_job(opts, manifest, out, job), product(opts.seeds, opts.policies)):
            rows.append(row)
            print(row['seed'], row['policy'], row['rounds'], row['stop'], round(row['play_s'], 3), flush=True)
    write(out / 'results.json', dict(attempts=rows, stops=Counter(r['stop'] for r in rows)))
    return int(any(r['error'] for r in rows))


if __name__ == '__main__':
    raise SystemExit(main())
