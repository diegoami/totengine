#!/usr/bin/env python3
"""Per-edition writable workspaces for research runs (#790).

The original installations are read-only references. Anything a run writes goes
into a workspace of its own, one tree per edition:

  python3 tools/edition_workspace.py create --edition mge [--name smoke]
  python3 tools/edition_workspace.py env --edition mge --name smoke       # variables to source
  python3 tools/edition_workspace.py copy-runtime --edition mge --name smoke
  python3 tools/edition_workspace.py guard --path DIR                     # is DIR safe to write into?

A workspace lives under TOTENGINE_WORK_DIR (default: work/ under TOTENGINE_DATA_DIR,
else ~/totengine-data/work) and holds, for each edition, config, saves, runs,
wine (the prefix for that edition only), captures, logs, tmp, evidence and cache.
A named run adds runs/<name>/. The ToT oracle rig keeps its own conventions
(~/.wine_civ2tot, display :99, tools/oracle/README.md); this tool neither uses
nor changes them.

Three refusals, each checked before anything is written:
  - a path inside an installation (CIVTOT_HOME, CIVMGE_HOME, or the same
    installations under the data directory) is never written to;
  - a workspace never holds a hard link, and no link of its own points into an
    installation: copies are real copies;
  - a workspace whose Wine prefix a live process is using (its WINEPREFIX) is
    left alone.

An explicit edition never borrows the other one's installation: copy-runtime for
MGE needs an MGE root that the inventory identifies as MGE, and it fails by name
otherwise. It records the installation's fingerprints before and after, so a run
can show that the original was not touched.
"""
import argparse
import json
import os
import re
import shlex
import shutil
import sys

import install_inventory as inv

LAYOUT = ('config', 'saves', 'runs', 'wine', 'captures', 'logs', 'tmp', 'evidence', 'cache')
RUN_LAYOUT = ('home', 'captures', 'logs', 'tmp')
# What a runtime copy needs; media, saves, logs and options stay out of it.
RUNTIME_SUFFIXES = ('.exe', '.dll', '.txt', '.gif', '.bmp', '.mp', '.scn', '.dll', '.ini', '.lua')
RUNTIME_SKIPPED = ('civ2.dat', 'civ.ini', 'civilog.txt')


class WorkspaceError(Exception):
    """Why nothing was written."""


def home_dir(env):
    return os.path.expanduser(env.get('HOME') or '~')


def work_root(env):
    default = os.path.join(env.get('TOTENGINE_DATA_DIR') or os.path.join(home_dir(env), 'totengine-data'), 'work')
    return os.path.abspath(os.path.expanduser(env.get('TOTENGINE_WORK_DIR') or default))


def installation_roots(env):
    """Every directory this environment treats as an original installation."""
    roots = []
    for edition in inv.EDITIONS:
        path, _source = inv.resolve(edition, env, None)
        if path:
            roots.append(path)
    return roots


def inside(path, root):
    path, root = os.path.realpath(path), os.path.realpath(root)
    return path == root or path.startswith(root.rstrip(os.sep) + os.sep)


def guard(path, env):
    """Raise unless `path` is safe to write into; returns the checks made."""
    if not os.path.exists(path):
        raise WorkspaceError('%s does not exist' % path)
    notes = []
    for root in installation_roots(env):
        if os.path.isdir(root) and (inside(path, root) or inside(root, path)):
            raise WorkspaceError('%s is inside, or contains, the installation %s: installations are read-only'
                                 % (path, root))
    checked = 0
    for current, dirs, files in os.walk(path):
        for name in dirs + files:
            full = os.path.join(current, name)
            info = os.lstat(full)
            checked += 1
            if os.path.islink(full):
                target = os.path.realpath(full)
                for root in installation_roots(env):
                    if os.path.isdir(root) and inside(target, root):
                        raise WorkspaceError('%s links into the installation %s' % (full, root))
            elif not os.path.isdir(full) and info.st_nlink > 1:
                raise WorkspaceError('%s has %d links: a workspace holds real copies, never hard links'
                                     % (full, info.st_nlink))
    notes.append('%d entries: no hard links, no links into an installation' % checked)
    return notes


def in_use(prefix):
    """Processes whose WINEPREFIX lies under `prefix` (their pids)."""
    found = []
    for pid in os.listdir('/proc') if os.path.isdir('/proc') else []:
        if not pid.isdigit():
            continue
        try:
            with open('/proc/%s/environ' % pid, 'rb') as f:
                values = f.read().split(b'\0')
        except OSError:
            continue
        for value in values:
            if value.startswith(b'WINEPREFIX=') and inside(
                    os.path.realpath(value.partition(b'=')[2].decode('utf-8', 'replace')), prefix):
                found.append(int(pid))
                break
    return sorted(found)


def workspace(edition, env, name=None):
    base = os.path.join(work_root(env), edition)
    return os.path.join(base, 'runs', name) if name else base


def create(edition, env, name=None, log=print):
    path = workspace(edition, env, name)
    parents = [path]
    if name:
        parents.append(workspace(edition, env))
    for parent in parents:
        for root in installation_roots(env):
            if os.path.isdir(root) and inside(parent, root):
                raise WorkspaceError('%s would be inside the installation %s' % (parent, root))
    prefix = os.path.join(workspace(edition, env), 'wine')
    busy = in_use(prefix)
    if busy:
        raise WorkspaceError('the %s workspace is in use by process %s (WINEPREFIX under %s)'
                             % (edition, ', '.join(map(str, busy)), prefix))
    made = []
    for folder in LAYOUT:
        target = os.path.join(workspace(edition, env), folder)
        if not os.path.isdir(target):
            os.makedirs(target, exist_ok=True)
            made.append(target)
    if name and not re.fullmatch(r'[A-Za-z0-9_.-]+', name):
        raise WorkspaceError('a run name holds letters, digits, dot, dash and underscore only')
    if name:
        for folder in RUN_LAYOUT:
            target = os.path.join(path, folder)
            if not os.path.isdir(target):
                os.makedirs(target, exist_ok=True)
                made.append(target)
    log('%s workspace: %s%s' % (edition, path, ' (created)' if made else ' (already there)'))
    return path


def variables(edition, env, name=None):
    """The variables a shell sources for one run of one edition."""
    base = workspace(edition, env)
    run = workspace(edition, env, name)
    home = inv.resolve(edition, env, None)[0]
    values = [('TOT_EDITION', edition), ('TOT_WORK', base), ('WINEPREFIX', os.path.join(base, 'wine'))]
    if name:
        values.append(('TOT_RUN', run))
    if home:
        values.append((inv.ENV_HOME[edition], home))
    return values


def fingerprint(root, edition):
    """Executables and data files of an installation, by SHA-256."""
    info = inv.inventory_root(root, edition)
    if info.get('status') != 'ok':
        raise WorkspaceError('%s is not a usable %s installation: %s'
                             % (root, edition, info.get('status') or info['notes']))
    files = {name: item['sha256'] for name, item in info['executables'].items()}
    files.update({name: f['sha256'] for name, f in info['data_files'].items()})
    files.update({name: f['sha256'] for name, f in info['config_files'].items()})
    return files, info


def copy_runtime(edition, env, name, log=print):
    """A private, complete-enough copy of the edition's runtime files under a run."""
    root, source = inv.resolve(edition, env, None)
    if not root:
        raise WorkspaceError('%s is not set: the %s installation is needed, and only that edition will do'
                             % (inv.ENV_HOME[edition], edition))
    before, info = fingerprint(root, edition)
    run = create(edition, env, name)
    game = os.path.join(run, 'game')
    copied = 0
    for entry in sorted(os.listdir(root)):
        path = os.path.join(root, entry)
        low = entry.lower()
        keep = os.path.isfile(path) and low.endswith(RUNTIME_SUFFIXES) and low not in RUNTIME_SKIPPED
        keep = keep or (os.path.isdir(path) and low in ('sound', 'scenario', 'ereg', 'original',
                                                        'extendedoriginal', 'fantasy', 'scifi', 'lua', 'totpp'))
        if not keep:
            continue
        target = os.path.join(game, entry)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        if os.path.isdir(path):
            shutil.copytree(path, target, symlinks=False, ignore_dangling_symlinks=True)
        else:
            shutil.copy2(path, target)   # a copy, never a link
        copied += 1
    guard(run, env)
    after, _info = fingerprint(root, edition)
    if before != after:
        raise WorkspaceError('%s changed while it was being copied; the copy under %s is not trustworthy'
                             % (root, run))
    record = {'edition': edition, 'installation': info.get('edition_detected'), 'source': os.path.basename(root),
              'copied_entries': copied, 'installation_fingerprints': before,
              'executables': {n: i.get('label') for n, i in info['executables'].items()},
              'note': 'a working copy for bounded experiments; the installation itself was not written to'}
    with open(os.path.join(run, 'working-copy.json'), 'w', encoding='utf-8') as f:
        json.dump(record, f, indent=1, sort_keys=True)
        f.write('\n')
    log('%s: copied %d entries of %s into %s; the installation\'s fingerprints are unchanged'
        % (edition, copied, root, game))
    return game


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('command', choices=('create', 'env', 'copy-runtime', 'guard', 'in-use'))
    ap.add_argument('--edition', choices=inv.EDITIONS)
    ap.add_argument('--name', help='a named run under runs/')
    ap.add_argument('--path', help='guard: the directory to check')
    args = ap.parse_args(argv)
    env = dict(os.environ)
    try:
        if args.command == 'guard':
            if not args.path:
                ap.error('guard needs --path')
            for note in guard(args.path, env):
                print('ok: %s' % note)
            return 0
        if not args.edition:
            ap.error('--edition is needed')
        if args.command == 'create':
            create(args.edition, env, args.name)
        elif args.command == 'env':
            if not os.path.isdir(workspace(args.edition, env)):
                raise WorkspaceError('no %s workspace yet; create it first' % args.edition)
            for key, value in variables(args.edition, env, args.name):
                print('export %s=%s' % (key, shlex.quote(value)))
        elif args.command == 'copy-runtime':
            if not args.name:
                ap.error('copy-runtime needs --name (the run the copy belongs to)')
            copy_runtime(args.edition, env, args.name)
        else:
            busy = in_use(os.path.join(workspace(args.edition, env), 'wine'))
            print('%s workspace: %s' % (args.edition, 'in use by process %s' % ', '.join(map(str, busy))
                                        if busy else 'not in use'))
            return 1 if busy else 0
        return 0
    except WorkspaceError as e:
        print(str(e), file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
