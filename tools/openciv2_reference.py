#!/usr/bin/env python3
"""Locate and identify the OpenCiv2 reference checkouts, and check them against their pins.

Two different projects are called OpenCiv2, and both are research references for
ToTEngine (#776):

  fork       OPENCIV2_REFERENCE             the owner's fork of openciv2/openciv2, the C/C++
                                              reconstruction of Multiplayer Gold Edition
  cleanroom  OPENCIV2_CLEANROOM_REFERENCE   PeterJohnson/openciv2-cleanroom, the C# implementation
                                              built from 65 behavioural specifications

  python3 tools/openciv2_reference.py                      # both, as a table
  python3 tools/openciv2_reference.py --reference cleanroom --json
  python3 tools/openciv2_reference.py --ensure cleanroom     # prints the path to use
  python3 tools/openciv2_reference.py --check-mge "$CIVMGE_HOME" [--control-exe DISC_CIV2_EXE] --out FILE

Nothing here writes into an existing reference checkout: git is asked with
--no-optional-locks, so not even its index is touched. --ensure (used by
tools/cloud_setup.sh) only creates a managed copy under references/ of the data
directory when no checkout at the pin can be found, and moves only such a managed
copy to the pin. A checkout is resolved
from its variable, then from the directory beside this repository, then from
references/ under the data directory. A revision other than the pin is reported,
never corrected.

--check-mge establishes whether an MGE installation is the build the Cleanroom's
specifications cite: by the files it hashes (compared byte for byte) and by the
code addresses its documents cite (each should begin an instruction in this
build). A different build given with --control-exe shows what a non-match looks
like. Agreement here lets the Cleanroom's addresses be read in our build; it
does not make the two implementations agree, and it is not a substitute for
observing the original game.
"""
import argparse
import json
import os
import re
import shutil
import struct
import subprocess
import sys

SCHEMA = 'totengine-openciv2-reference/1'
REFERENCES = {
    'fork': dict(variable='OPENCIV2_REFERENCE', url='https://github.com/diegoami/openciv2',
                 upstream='https://github.com/openciv2/openciv2', directory='openciv2',
                 revision='8b446f50abdfa7b9e2ec13af3c3176021e896b97',
                 kind='openciv2-reconstruction', marker='src/auto/ai.cpp',
                 what='C/C++ reconstruction of MGE; the former richardpenman/civ2'),
    'cleanroom': dict(variable='OPENCIV2_CLEANROOM_REFERENCE',
                      url='https://github.com/PeterJohnson/openciv2-cleanroom', upstream=None,
                      directory='openciv2-cleanroom',
                      revision='b7b57c01760528cb86d5df0bd1068bd4d31333c6',
                      kind='openciv2-cleanroom', marker='docs/algorithms/README.md',
                      what='C#/.NET implementation of MGE 5.4.0f patch 3 from 65 specifications'),
}
# Where the Cleanroom's documents keep the identities of the installation they cite.
CITED_DOCS = ('docs/algorithms', 'docs/testing', 'docs/conformance')
FILE_EXTENSIONS = ('exe', 'dll', 'txt', 'gif', 'mp', 'sav', 'scn', 'dat', 'avi', 'bmp')
ROW = re.compile(r'^\|\s*`?(?:[Cc]iv2/)?([A-Za-z0-9_.\- ]+\.(?:%s))`?\s*\|\s*`([0-9a-f]{64})`\s*\|' % '|'.join(FILE_EXTENSIONS), re.I)
def inside_other_directory(line, start):
    """True when the name at `start` follows `<dir>/` and <dir> is not Civ2, the folder
    the documents name their installation by; any other directory is not its root."""
    j = start - 1
    if j < 0 or line[j] != '/':
        return False
    k = j
    while k > 0 and (line[k - 1].isalnum() or line[k - 1] in '_.-'):
        k -= 1
    return line[k:j].lower() != 'civ2'
PROSE = re.compile(r'`?([A-Za-z0-9_.\-]+\.(?:%s))`?[^`\n]{0,80}`([0-9a-f]{64})`' % '|'.join(FILE_EXTENSIONS), re.I)
ADDRESS = re.compile(r'(?<![0-9A-Fa-fx])0x([0-9a-f]{6,8})(?![0-9A-Fa-f])|(?<![0-9A-Fa-f])00([0-9a-f]{6})(?![0-9A-Fa-f])')


def repo_root():
    return os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def home_dir(env):
    return os.path.expanduser(env.get('HOME') or '~')


def data_dir(env):
    return os.path.expanduser(env['TOTENGINE_DATA_DIR']) if env.get('TOTENGINE_DATA_DIR') \
        else os.path.join(home_dir(env), 'totengine-data')


def candidates(name, env):
    spec = REFERENCES[name]
    beside = os.path.join(os.path.dirname(repo_root()), spec['directory'])
    found = [(os.path.expanduser(env[spec['variable']]), spec['variable'])] if env.get(spec['variable']) else []
    return found + [(beside, 'beside this repository'),
                    (os.path.join(data_dir(env), 'references', spec['directory']), 'data directory')]


def normalize_url(url):
    """git@host:path and https://host/path compared alike; credentials never kept."""
    m = re.match(r'(?:git@|ssh://git@)([^:/]+)[:/](.+?)(?:\.git)?/?$', url or '')
    if m:
        return 'https://%s/%s' % (m.groups())
    m = re.match(r'https?://(?:[^@/]+@)?([^/]+)/(.+?)(?:\.git)?/?(?:[?#].*)?$', url or '')
    return 'https://%s/%s' % m.groups() if m else (url or '')


def git(path, *args):
    out = subprocess.run(['git', '--no-optional-locks', '-C', path] + list(args),
                         capture_output=True, text=True)
    return out.returncode, out.stdout.strip()


def describe(path, name, env):
    spec = REFERENCES[name]
    info = {'kind': spec['kind'], 'directory': os.path.basename(path.rstrip('/'))}
    if not os.path.isdir(os.path.join(path, '.git')) and not os.path.isfile(os.path.join(path, '.git')):
        info['status'] = 'not a git checkout'
        return info
    code, revision = git(path, 'rev-parse', 'HEAD')
    if code:
        info['status'] = 'unreadable git checkout'
        return info
    info['revision'] = revision
    _c, branch = git(path, 'rev-parse', '--abbrev-ref', 'HEAD')
    info['branch'] = None if branch == 'HEAD' else branch
    _c, remotes = git(path, 'remote')
    urls = {}
    for remote in remotes.split():
        _c, url = git(path, 'remote', 'get-url', remote)
        urls[remote] = normalize_url(url)
    info['remotes'] = urls
    _c, porcelain = git(path, 'status', '--porcelain')
    info['local_changes'] = len([l for l in porcelain.splitlines() if l.strip()])
    wanted = {u.lower() for u in (spec['url'], spec['upstream']) if u}
    matched = [r for r, u in urls.items() if u.rstrip('/').lower() in wanted]
    info['identity'] = 'recognized' if matched and os.path.exists(os.path.join(path, spec['marker'])) \
        else 'unrecognized'
    info['pin_matches'] = revision == spec['revision']
    code, _out = git(path, 'merge-base', '--is-ancestor', spec['revision'], 'HEAD')
    info['pin_is_ancestor'] = code == 0 and revision != spec['revision']
    if revision == spec['revision']:
        info['status'] = 'at the pinned revision'
    elif info['pin_is_ancestor']:
        info['status'] = 'newer than the pin (the pin is an ancestor)'
    else:
        code, contains = git(path, 'merge-base', '--is-ancestor', 'HEAD', spec['revision'])
        info['status'] = 'older than the pin' if code == 0 else 'does not contain the pin'
    return info


def locate(name, env):
    for given, source in candidates(name, env):
        if given and os.path.isdir(given):
            return given, source
    return None, None


def code_range_and_starts(exe):
    """(low, high, instruction starts) of the .text section, by a linear objdump sweep."""
    with open(exe, 'rb') as f:
        data = f.read()
    off = struct.unpack_from('<I', data, 0x3c)[0]
    nsec, optsz = struct.unpack_from('<H', data, off + 6)[0], struct.unpack_from('<H', data, off + 20)[0]
    base = struct.unpack_from('<I', data, off + 24 + 28)[0]
    so = off + 24 + optsz
    for _ in range(nsec):
        name = data[so:so + 8].rstrip(b'\0').decode('latin1')
        vsz, va, _rsz, _rptr = struct.unpack_from('<IIII', data, so + 8)
        if name == '.text':
            low, high = base + va, base + va + vsz
            break
        so += 40
    else:
        raise ValueError('no .text section')
    out = subprocess.run(['objdump', '-d', '-M', 'intel', '--start-address=%#x' % low,
                          '--stop-address=%#x' % high, exe], capture_output=True, text=True)
    starts = {int(m.group(1), 16) for m in re.finditer(r'^\s*([0-9a-f]+):\s', out.stdout, re.M)}
    return low, high, starts


def cited_identities(reference):
    """(files: name -> {sha256}, addresses: set) the Cleanroom's documents cite."""
    files, addresses = {}, set()
    for folder in CITED_DOCS:
        root = os.path.join(reference, folder)
        for dirpath, _dirs, names in os.walk(root):
            for name in names:
                if not name.endswith('.md'):
                    continue
                with open(os.path.join(dirpath, name), errors='replace') as f:
                    for line in f:
                        m = ROW.match(line)
                        if m:
                            files.setdefault(m.group(1), set()).add(m.group(2))
                        for m in PROSE.finditer(line):
                            if not inside_other_directory(line, m.start(1)):
                                files.setdefault(m.group(1), set()).add(m.group(2))
                        for m in ADDRESS.finditer(line):
                            addresses.add(int(m.group(1) or m.group(2), 16))
    return files, addresses


def check_mge(root, reference, control_exe=None):
    import hashlib
    index = {n.lower(): n for n in os.listdir(root)}
    files, addresses = cited_identities(reference)
    result = {'schema': SCHEMA, 'check': 'mge-against-cleanroom-citations', 'root': os.path.basename(root.rstrip('/')),
              'cited_documents': list(CITED_DOCS), 'files': [], 'addresses': None}
    for name, shas in sorted(files.items(), key=lambda kv: kv[0].lower()):
        local = index.get(name.lower())
        row = {'file': name, 'cited_sha256': sorted(shas)}
        if local:
            with open(os.path.join(root, local), 'rb') as f:
                actual = hashlib.sha256(f.read()).hexdigest()
            row.update(local_name=local, local_sha256=actual, identical=actual in shas)
        else:
            row.update(local_name=None, identical=None)
        result['files'].append(row)
    exe = index.get('civ2.exe')
    if exe and addresses:
        low, high, starts = code_range_and_starts(os.path.join(root, exe))
        inside = sorted(a for a in addresses if low <= a < high)
        off = [a for a in inside if a not in starts]
        result['addresses'] = {
            'executable': exe, 'code_range': ['0x%x' % low, '0x%x' % high],
            'cited': len(addresses), 'inside_code': len(inside), 'on_instruction_boundary': len(inside) - len(off),
            'off_boundary': ['0x%x' % a for a in off]}
        if control_exe:
            clow, chigh, cstarts = code_range_and_starts(control_exe)
            cin = [a for a in addresses if clow <= a < chigh]
            result['control'] = {'executable': os.path.basename(control_exe),
                                 'code_range': ['0x%x' % clow, '0x%x' % chigh], 'inside_code': len(cin),
                                 'on_instruction_boundary': sum(1 for a in cin if a in cstarts)}
    return result


def under(path, folder):
    """True when path is folder or lies inside it."""
    path, folder = os.path.realpath(path), os.path.realpath(folder)
    return path == folder or path.startswith(folder.rstrip(os.sep) + os.sep)


def ensure(name, env, log=print):
    """(path or None, notes): a checkout of this reference at its pin, found or made."""
    spec = REFERENCES[name]
    managed_root = os.path.join(data_dir(env), 'references')
    target = os.path.join(managed_root, spec['directory'])
    notes = []
    path, _source = locate(name, env)
    if path and not under(path, target):
        info = describe(path, name, env)
        if info['status'] == 'at the pinned revision':
            return path, notes
        log('%s: %s is %s; the pin is %s' % (name, path, info['status'], spec['revision'][:12]))
        notes.append('%s is not managed here and not at the pin, so it was left alone' % path)
    path = target if os.path.isdir(os.path.join(target, '.git')) else None
    if path:
        info = describe(path, name, env)
        if info['status'] == 'at the pinned revision':
            return path, notes
        if info.get('identity') != 'recognized':
            return None, notes + ['%s is not recognized as this reference; it was left alone' % path]
        if info['local_changes']:
            return None, notes + ['the managed copy %s has local changes; it was left alone' % path]
        fetch = git(path, 'fetch', '--quiet', 'origin')
        moved = git(path, 'checkout', '--quiet', '--detach', spec['revision'])
        if fetch[0] or moved[0] or describe(path, name, env)['status'] != 'at the pinned revision':
            return None, notes + ['the managed copy %s could not be moved to the pin (no network?)' % path]
        return path, notes + ['moved the managed copy %s to the pin' % path]
    if os.path.lexists(target):
        return None, notes + ['%s exists but is not a usable checkout; it was left alone' % target]
    if shutil.which('git') is None:
        return None, notes + ['git is not installed']
    os.makedirs(managed_root, exist_ok=True)
    log('%s: cloning %s at %s into references/' % (name, spec['url'], spec['revision'][:12]))
    cloned = subprocess.run(['git', 'clone', '--quiet', spec['url'], target], capture_output=True, text=True)
    moved = subprocess.run(['git', '--no-optional-locks', '-C', target, 'checkout', '--quiet', '--detach',
                            spec['revision']], capture_output=True, text=True)
    if cloned.returncode or moved.returncode or describe(target, name, env)['status'] != 'at the pinned revision':
        shutil.rmtree(target, ignore_errors=True)
        return None, notes + ['cloning %s failed (no network, or the repository moved)' % spec['url']]
    return target, notes + ['cloned a managed copy under the data directory']


def report(env, names):
    out = {'schema': SCHEMA, 'references': {}}
    for name in names:
        spec = REFERENCES[name]
        path, source = locate(name, env)
        entry = {'expected': {'repository': spec['url'], 'revision': spec['revision'],
                              'variable': spec['variable'], 'kind': spec['kind']}}
        if path is None:
            entry.update(status='not found')
        else:
            entry.update(describe(path, name, env), source=source)
        out['references'][name] = entry
    out['ok'] = all(e.get('status') == 'at the pinned revision' and e.get('local_changes') == 0
                    and e.get('identity') == 'recognized' for e in out['references'].values())
    return out


def print_report(out):
    for name, entry in out['references'].items():
        print('%s: %s' % (name, entry['status']))
        print('  expected %s at %s' % (entry['expected']['repository'], entry['expected']['revision'][:12]))
        if entry['status'] == 'not found':
            print('  set %s, or restore it with: bash tools/cloud_setup.sh references'
                  % entry['expected']['variable'])
            continue
        print('  identity %s; branch %s; local changes %d; from %s'
              % (entry.get('identity'), entry.get('branch'), entry.get('local_changes', 0), entry.get('source')))
        for remote, url in (entry.get('remotes') or {}).items():
            note = '  (the expected repository)' if url == entry['expected']['repository'].lower() \
                else '  (the upstream)' if url == (REFERENCES[name]['upstream'] or '').lower() else ''
            print('  remote %s %s%s' % (remote, url, note))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--reference', action='append', choices=list(REFERENCES), help='fork or cleanroom; default: both')
    ap.add_argument('--json', action='store_true', help='machine-readable output')
    ap.add_argument('--check-mge', metavar='ROOT', help='compare an MGE installation with the Cleanroom citations')
    ap.add_argument('--ensure', action='append', nargs='*', choices=list(REFERENCES), metavar='NAME',
                    help='make a checkout at the pin available (prints its path); default: both')
    ap.add_argument('--control-exe', help='with --check-mge: a civ2.exe of another build, for contrast')
    ap.add_argument('--out', help='write the JSON record here (no absolute paths)')
    args = ap.parse_args(argv)
    env = dict(os.environ)
    result = {}
    if args.ensure is not None:
        notes, status = [], 0
        for name in [n for group in args.ensure for n in group] or list(REFERENCES):
            path, found = ensure(name, env)
            notes += ['%s: %s' % (name, n) for n in found]
            if path:
                info = describe(path, name, env)
                result.setdefault('ensured', {})[name] = {'path': path, 'status': info['status']}
                if info['status'] != 'at the pinned revision':
                    status = 1
            else:
                status = 1
        result['notes'] = notes
        if args.json:
            print(json.dumps(result, indent=2, sort_keys=True))
        else:
            for note in notes:
                print('note: %s' % note)
            for name, entry in result.get('ensured', {}).items():
                print('%s\t%s\t%s' % (name, entry['status'], entry['path']))
        return status
    if args.check_mge:
        cleanroom, _source = locate('cleanroom', env)
        if not cleanroom:
            print('openciv2_reference: the Cleanroom checkout is not available for --check-mge', file=sys.stderr)
            return 1
        result = check_mge(args.check_mge, cleanroom, args.control_exe)
        status = 0 if result['addresses'] and result['addresses']['on_instruction_boundary'] > 0 else 1
    else:
        result = report(env, args.reference or list(REFERENCES))
        status = 0 if result['ok'] else 1
    if args.out:
        with open(args.out, 'w', encoding='utf-8') as f:
            json.dump(result, f, indent=1, sort_keys=True)
            f.write('\n')
    if args.json:
        print(json.dumps(result, indent=2, sort_keys=True))
    elif result.get('check'):
        same = [r for r in result['files'] if r['identical']]
        differ = [r for r in result['files'] if r['identical'] is False]
        absent = [r for r in result['files'] if r['identical'] is None]
        print('%s: %d cited file(s) identical, %d differ, %d not in this root'
              % (result['root'], len(same), len(differ), len(absent)))
        for row in differ:
            print('  differs: %s (cited %s, local %s)' % (row['file'], row['cited_sha256'][0][:12],
                                                         row['local_sha256'][:12]))
        a = result['addresses']
        if a:
            print('cited addresses: %d; inside the code section %d; on an instruction boundary %d (%.1f%%)'
                  % (a['cited'], a['inside_code'], a['on_instruction_boundary'],
                     100.0 * a['on_instruction_boundary'] / max(1, a['inside_code'])))
            if a['off_boundary']:
                print('  not on a boundary: %s' % ', '.join(a['off_boundary'][:12]))
        c = result.get('control')
        if c:
            print('control %s: inside code %d, on a boundary %d (%.1f%%)'
                  % (c['executable'], c['inside_code'], c['on_instruction_boundary'],
                     100.0 * c['on_instruction_boundary'] / max(1, c['inside_code'])))
    else:
        print_report(result)
    return status


if __name__ == '__main__':
    sys.exit(main())
