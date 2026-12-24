#!/usr/bin/env python3
"""Restore ToTEngine's private fixtures as the Drive manifest describes them (#791).

The manifest, docs/private-artifacts.json, names each artifact: where it lives on the
fixture Drive, its parts with sizes and SHA-256 values, the SHA-256 of the joined
archive, the top-level directories it extracts to and the files a usable restore
must contain. This tool reads it and never guesses:

  python3 tools/restore_fixtures.py list
  python3 tools/restore_fixtures.py restore --editions tot,mge [--data-root DIR] [--parts-dir DIR]
  python3 tools/restore_fixtures.py verify  --editions all   [--data-root DIR]
  python3 tools/restore_fixtures.py pack --member NAME=DIR [--member ...] --out ARCHIVE.tar.gz

Restore, per artifact: parts are fetched with `rclone copyto` from the remote
named in the manifest (a TOTENGINE_RCLONE_CONFIG secret supplies its configuration)
or copied from a private directory given with --parts-dir; each part is checked
against its size and, when the manifest has it, its SHA-256; the joined archive is
hashed while it streams into extraction and must match; every required file must
then exist. Only then do the members move into the data root and a receipt is
written. Any failure removes the staging directory, leaves the data root as it
was, and exits non-zero naming the artifact. A part that arrived complete is kept
under .downloads/ and reused, so a repeated run costs nothing; an incomplete or
corrupt part is fetched again. Nothing is ever deleted from the Drive: uploads are
`rclone copy` and this tool only reads.

An artifact with "format": "file" is one file stored as it is (a disc image), not an archive.

`pack` makes a deterministic archive (sorted names, fixed times, no ownership)
from directories, so the same files always give the same SHA-256 and content
identity, and prints what the manifest needs. It never follows symlinks.
"""
import argparse
import datetime
import gzip
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

SCHEMA = 'totengine-private-artifacts/1'
HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_MANIFEST = os.path.join(os.path.dirname(HERE), 'docs', 'private-artifacts.json')
RECEIPT = '.totengine-restore.json'
EPOCH = '2000-01-01T00:00:00Z'


class RestoreError(Exception):
    """What stopped the restore; the message names the artifact and the part."""


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for block in iter(lambda: f.read(1 << 20), b''):
            h.update(block)
    return h.hexdigest()


def load_manifest(path=None):
    with open(path or DEFAULT_MANIFEST, encoding='utf-8') as f:
        data = json.load(f)
    if data.get('schema') != SCHEMA:
        raise RestoreError('manifest schema %r is not %s' % (data.get('schema'), SCHEMA))
    for name, art in data['artifacts'].items():
        for key in ('editions', 'path', 'archive', 'parts', 'sha256', 'members', 'required'):
            if key not in art:
                raise RestoreError('artifact %s lacks %s' % (name, key))
        if not re.fullmatch(r'[0-9a-f]{64}', art['sha256']):
            raise RestoreError('artifact %s has no archive SHA-256' % name)
        if sum(p['size'] for p in art['parts']) != art.get('bytes', sum(p['size'] for p in art['parts'])):
            raise RestoreError('artifact %s: its parts do not add up to its size' % name)
    return data


def select(manifest, editions):
    if not editions:
        raise RestoreError('choose an edition')
    names = [n for n, a in manifest['artifacts'].items() if set(a['editions']) & set(editions)]
    missing = set(editions) - {e for n in names for e in manifest['artifacts'][n]['editions']}
    if missing:
        raise RestoreError('the manifest has no artifact for: %s' % ', '.join(sorted(missing)))
    return names


def members_ok(artifact):
    """(top-level names allowed, required paths) of an artifact."""
    return set(artifact['members']), list(artifact['required'])


class Chained(io.RawIOBase):
    """One read-only stream over several files in order, hashing what went through."""

    def __init__(self, paths):
        super().__init__()
        self.paths, self.current, self.digest, self.size = iter(paths), None, hashlib.sha256(), 0

    def readable(self):
        return True

    def readinto(self, b):
        while self.current is None:
            try:
                self.current = open(next(self.paths), 'rb')
            except StopIteration:
                return 0
        n = self.current.readinto(b)
        if n == 0:
            self.current.close()
            self.current = None
            return self.readinto(b)
        self.digest.update(memoryview(b)[:n])
        self.size += n
        return n


def check_part(path, part, label):
    """A part is complete only at its recorded size and, when there is one, its recorded SHA-256."""
    size = os.path.getsize(path) if os.path.isfile(path) else None
    if size != part['size']:
        raise RestoreError('%s: %s is %s, not %d bytes' % (
            label, part['name'], 'missing' if size is None else '%d bytes long' % size, part['size']))
    if part.get('sha256') and sha256_file(path) != part['sha256']:
        raise RestoreError('%s: %s does not match its SHA-256' % (label, part['name']))


# rclone's exit status, as its documentation gives them.
RCLONE_STATUS = {1: 'usage or syntax error', 2: 'an error not otherwise categorised', 3: 'directory not found',
                 4: 'file not found', 5: 'temporary error, the retries were exhausted', 6: 'less serious errors',
                 7: 'fatal error', 8: 'transfer limit exceeded', 10: 'insufficient storage'}
LONG_VALUE = re.compile(r'[A-Za-z0-9_\-.]{40,}')


def last_error(text):
    """The last ERROR or NOTICE line of rclone's output, its prefix and credentials gone."""
    lines = [l for l in (text or '').splitlines() if 'ERROR: ' in l or 'NOTICE: ' in l]
    if not lines:
        return ''
    line = lines[-1]
    line = line[line.rindex('ERROR: ') + 7:] if 'ERROR: ' in line else line[line.rindex('NOTICE: ') + 8:]
    return '; ' + LONG_VALUE.sub('<blanked>', line)[:160]


_WRITTEN = {}


def rclone_config(stage):
    """--config for rclone when a secret supplies it: written once per staging directory."""
    secret = os.environ.get('TOTENGINE_RCLONE_CONFIG')
    if not secret:
        return []
    path = os.path.join(stage, 'rclone.conf')
    if stage not in _WRITTEN:
        fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        with os.fdopen(fd, 'w') as f:
            f.write(secret)
        _WRITTEN[stage] = secret
    elif _WRITTEN[stage] != secret:
        raise RestoreError('TOTENGINE_RCLONE_CONFIG changed during the restore')
    return ['--config', path]


def remote_path(manifest, artifact, part):
    """Where a part lives on the remote: the manifest's root is part of the path."""
    folders = [piece.strip('/') for piece in (manifest.get('root', ''), artifact['path'])]
    return '%s:%s' % (manifest['remote'], '/'.join(folders + [part['name']]))


def fetch(artifact, name, cache, manifest, parts_dir, stage, log):
    """Bring every part into the cache, verified; reuse what is already complete."""
    paths = []
    for part in artifact['parts']:
        target = os.path.join(cache, part['name'])
        if os.path.isfile(target):
            try:
                check_part(target, part, name)
                log('  %s: already downloaded and verified' % part['name'])
                paths.append(target)
                continue
            except RestoreError as e:
                log('  %s' % e)
                os.remove(target)
        if parts_dir:
            source = os.path.join(parts_dir, part['name'])
            if not os.path.isfile(source):
                raise RestoreError('%s: %s is not in %s' % (name, part['name'], parts_dir))
            os.makedirs(cache, exist_ok=True)
            shutil.copyfile(source, target + '.partial')
        else:
            os.makedirs(cache, exist_ok=True)
            if not shutil.which('rclone'):
                raise RestoreError('rclone is not installed; install it or pass --parts-dir')
            command = ['rclone'] + rclone_config(stage) + [
                'copyto', '--retries', '3', '--transfers', '1', '--low-level-retries', '10',
                remote_path(manifest, artifact, part), target + '.partial']
            log('  downloading %s (%d bytes)' % (part['name'], part['size']))
            run = subprocess.run(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
            if run.returncode:
                # Its status and its last error line, with anything long enough to be a
                # credential blanked: rclone's output could echo the remote.
                raise RestoreError('%s: rclone could not fetch %s (exit %d%s%s)' % (
                    name, part['name'], run.returncode,
                    ': ' + RCLONE_STATUS[run.returncode] if run.returncode in RCLONE_STATUS else '',
                    last_error(run.stderr)))
        try:
            check_part(target + '.partial', part, name)
        except RestoreError:
            os.remove(target + '.partial')   # a partial or corrupt download is never kept
            raise
        os.replace(target + '.partial', target)
        paths.append(target)
    return paths


def restore(artifact, name, data_root, manifest, parts_dir=None, log=print):
    """Extract one artifact's members into data_root, or explain why not."""
    allowed, required = members_ok(artifact)
    receipt_path = os.path.join(data_root, RECEIPT)
    receipt = {}
    if os.path.isfile(receipt_path):
        with open(receipt_path, encoding='utf-8') as f:
            receipt = json.load(f)
    done = receipt.get(name, {})
    if all(os.path.exists(os.path.join(data_root, r)) for r in required) and not os.environ.get('TOTENGINE_FORCE_RESTORE'):
        # A tree is complete when its files are there; a single file is complete only at its digest.
        intact = True
        if artifact.get('format') == 'file':
            with open(os.path.join(data_root, required[0]), 'rb') as f:
                intact = hashlib.sha256(f.read()).hexdigest() == artifact['sha256']
        if intact:
            how = 'digest %s' % artifact['sha256'][:12] if done.get('sha256') == artifact['sha256'] \
                else 'found complete, not restored by this tool'
            log('%s: already present (%s)' % (name, how))
            return 'present'
        log('%s: the file in place does not match the digest; it is fetched again' % name)
    if not (os.path.isdir(data_root) or not os.path.exists(data_root)):
        raise RestoreError('%s: data root %s is not a directory' % (name, data_root))
    os.makedirs(data_root, exist_ok=True)
    stage = tempfile.mkdtemp(prefix='.restore-%s-' % name, dir=data_root)
    try:
        cache = os.path.join(data_root, '.downloads', name)
        paths = fetch(artifact, name, cache, manifest, parts_dir, stage, log)
        stream = Chained(paths)
        out = os.path.join(stage, 'out')
        os.makedirs(out)
        seen = set()
        if artifact.get('format') == 'file':
            target = os.path.join(out, artifact['members'][0])
            os.makedirs(os.path.dirname(target), exist_ok=True)
            with open(target, 'wb') as f:
                for chunk in iter(lambda: stream.read(1 << 20), b''):
                    f.write(chunk)
            if stream.digest.hexdigest() != artifact['sha256'] or (
                    'bytes' in artifact and stream.size != artifact['bytes']):
                raise RestoreError('%s: the joined file does not match its SHA-256 (got %s)'
                                   % (name, stream.digest.hexdigest()[:12]))
            seen.add(artifact['members'][0].split('/')[0])
        else:
            try:
                with tarfile.open(fileobj=stream, mode='r|gz') as archive:
                    for member in archive:
                        top = member.name.split('/')[0]
                        if top not in allowed:
                            raise RestoreError('%s: unexpected archive member %r (allowed: %s)'
                                               % (name, member.name, ', '.join(sorted(allowed))))
                        archive.extract(member, out, filter='data')
                        seen.add(top)
                if stream.digest.hexdigest() != artifact['sha256'] or (
                        'bytes' in artifact and stream.size != artifact['bytes']):
                    raise RestoreError('%s: the joined archive does not match its SHA-256 (got %s)'
                                       % (name, stream.digest.hexdigest()[:12]))
            except tarfile.TarError as e:
                raise RestoreError('%s: the archive cannot be read (%s)' % (name, e))
            missing = [r for r in required if not os.path.exists(os.path.join(out, r))]
            if missing:
                raise RestoreError('%s: the restored tree lacks %s' % (name, ', '.join(missing)))
        make_private(out)   # the fixtures are the owner's copy of the original game
        # Everything is verified: now the swaps, each undoing the one before it on failure.
        stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        moved, placed = [], []
        try:
            for top in sorted(seen):
                destination = os.path.join(data_root, top)
                if os.path.lexists(destination):
                    aside = os.path.join(data_root, '.replaced-%s-%s' % (top, stamp))
                    os.rename(destination, aside)
                    moved.append((aside, destination))
                os.rename(os.path.join(out, top), destination)
                placed.append(destination)
        except OSError as e:
            for destination in reversed(placed):
                os.rename(destination, os.path.join(out, os.path.basename(destination)))
            for aside, destination in reversed(moved):
                os.rename(aside, destination)
            raise RestoreError('%s: could not move the restored tree into place (%s)' % (name, e))
        for aside, _destination in moved:
            log('  the tree it replaced is kept as %s; remove it yourself when sure'
                % os.path.basename(aside))
    finally:
        shutil.rmtree(stage, ignore_errors=True)
    receipt[name] = {'sha256': artifact['sha256'], 'path': artifact['path'],
                     'restored_at': datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ'),
                     'members': artifact['members']}
    with open(receipt_path, 'w', encoding='utf-8') as f:
        json.dump(receipt, f, indent=1, sort_keys=True)
        f.write('\n')
    os.chmod(receipt_path, 0o600)
    log('%s: restored %s (digest %s)' % (name, ', '.join(artifact['members']), artifact['sha256'][:12]))
    return 'restored'


def make_private(tree):
    """Owner-only permissions on everything restored, whatever the archive says."""
    for root, dirs, files in os.walk(tree):
        for path in [root] + [os.path.join(root, f) for f in files]:
            if not os.path.islink(path):
                os.chmod(path, 0o700 if os.path.isdir(path) or os.access(path, os.X_OK) else 0o600)


def verify(artifact, name, data_root):
    """Is everything the artifact promises where it should be?"""
    problems = [r for r in artifact['required'] if not os.path.exists(os.path.join(data_root, r))]
    cache = os.path.join(data_root, '.downloads', name)
    for part in artifact['parts']:
        path = os.path.join(cache, part['name'])
        if os.path.isfile(path):
            try:
                check_part(path, part, name)
            except RestoreError as e:
                problems.append(str(e))
    return problems


def pack(members, out):
    """A deterministic archive of directories: NAME=DIR pairs become NAME/... in it."""
    excluded = {'XDaemon.log', 'smeds.log'}

    def add(archive, name, path, stored):
        if should_skip(path) or os.path.basename(path) in excluded:
            return
        link = os.path.islink(path)
        if link:    # a toolchain is held together by its links; none may point out of its tree
            target = os.readlink(path)
            if os.path.isabs(target) or not os.path.realpath(path).startswith(
                    os.path.realpath(folder).rstrip(os.sep) + os.sep):
                raise RestoreError('pack: the link %s leaves %s' % (path, folder))
        info = archive.gettarinfo(path, stored)
        info.uid = info.gid = 0
        info.uname = info.gname = ''
        info.mtime = 946684800          # 2000-01-01: never the time on this machine
        info.mode = 0o755 if os.access(path, os.X_OK) else 0o644
        if link:
            archive.addfile(info)
            return
        with open(path, 'rb') as f:
            archive.addfile(info, f)

    # A gzip header without a name or a time, files in a fixed order: the same files
    # give the same bytes, so the archive's SHA-256 identifies its content.
    with open(out, 'wb') as raw:
        with gzip.GzipFile(filename='', mode='wb', fileobj=raw, compresslevel=9, mtime=0) as zipped:
            with tarfile.open(fileobj=zipped, mode='w|') as archive:
                for name, folder in members:
                    if not re.fullmatch(r'[A-Za-z0-9_.-]+', name) or not os.path.isdir(folder):
                        raise RestoreError('pack: %r is not a directory or not a plain name' % name)
                    files, folders = [], [folder]
                    while folders:
                        here = folders.pop(0)
                        entries = sorted(os.listdir(here))
                        for entry in entries:
                            path = os.path.join(here, entry)
                            if os.path.isdir(path) and not os.path.islink(path) \
                                    and not should_skip(path):
                                folders.append(path)
                            else:
                                files.append(path)
                    for path in files:
                        add(archive, name, path, os.path.join(name, os.path.relpath(path, folder)))
    return {'archive': os.path.basename(out), 'bytes': os.path.getsize(out), 'sha256': sha256_file(out)}


def should_skip(path):
    """Runtime state and shell folders a Windows installer leaves in a game directory."""
    name = os.path.basename(path).lower()
    if os.path.isdir(path):
        return name in {'appdata', 'desktop', 'documents', 'downloads', 'favorites', 'links', 'music',
                        'pictures', 'searches', 'videos', 'contacts', 'saved games', 'video', 'videos'} \
            and not any(f.lower().endswith(('.wav', '.avi', '.mp', '.scn', '.sav', '.gif', '.txt'))
                       for f in os.listdir(path))
    return name.endswith(('.sav', '.lnk', '.isu')) and name != 'tutorial.sav' or name in {
        'civ.ini', 'civ2.dat', 'xdaemon.log', 'smeds.log'} or name.startswith('uninstall ')


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('command', choices=('list', 'restore', 'verify', 'pack'))
    ap.add_argument('--editions', default='', help='comma-separated: tot, mge (or "all" for verify)')
    ap.add_argument('--data-root', default=os.environ.get('TOTENGINE_DATA_DIR')
                    or os.path.join(os.path.expanduser('~'), 'totengine-data'))
    ap.add_argument('--parts-dir', help='a private directory holding the parts (offline restore)')
    ap.add_argument('--manifest')
    ap.add_argument('--member', action='append', default=[], help='pack: NAME=DIRECTORY')
    ap.add_argument('--out', help='pack: the archive to write')
    args = ap.parse_args(argv)
    try:
        if args.command == 'pack':
            if not args.out or not args.member:
                ap.error('pack needs --out and at least one --member NAME=DIRECTORY')
            print(json.dumps(pack([m.split('=', 1) for m in args.member], args.out), indent=1, sort_keys=True))
            return 0
        manifest = load_manifest(args.manifest)
        if args.command == 'list':
            for name, art in manifest['artifacts'].items():
                print('%-10s editions %-9s %d bytes in %d part(s)  digest %s  members %s'
                      % (name, ','.join(art['editions']), art.get('bytes', 0), len(art['parts']),
                         art['sha256'][:12], ', '.join(art['members'])))
            return 0
        editions = [e for e in args.editions.replace(',', ' ').split() if e]
        if args.command == 'verify' and editions == ['all']:
            editions = sorted({e for a in manifest['artifacts'].values() for e in a['editions']})
        status = 0
        for name in select(manifest, editions):
            art = manifest['artifacts'][name]
            if args.command == 'verify':
                problems = verify(art, name, args.data_root)
                print('%s: %s' % (name, 'complete' if not problems else '; '.join(problems)))
                status = status or bool(problems)
            else:
                try:
                    restore(art, name, args.data_root, manifest, args.parts_dir)
                except (RestoreError, OSError, tarfile.TarError) as e:
                    message = str(e)
                    print('restore failed: %s' % (message if message.startswith(name + ':')
                                                  else '%s: %s' % (name, message)), file=sys.stderr)
                    status = 1
        return status
    except RestoreError as e:
        print(str(e), file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
