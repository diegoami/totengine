#!/usr/bin/env python3
"""Identify original Civilization II installations: Test of Time and Multiplayer Gold Edition.

Read-only: an installation is inspected, never executed or changed. A build is
identified by content (SHA-256, embedded version string, PE facts), never by file
name or size alone. Executable identity and effective resource identity are
reported separately (#789).

  python3 tools/install_inventory.py                # every edition: ToT, then MGE
  python3 tools/install_inventory.py --edition tot  # CIVTOT_HOME
  python3 tools/install_inventory.py --edition mge  # CIVMGE_HOME
  python3 tools/install_inventory.py --root DIR [--root DIR ...]
  python3 tools/install_inventory.py --all --json [--out FILE]
  python3 tools/install_inventory.py --fingerprint FILE   # a table entry for a new build

Root resolution, per edition, first match wins: --root; CIVTOT_HOME / CIVMGE_HOME;
TOTENGINE_DATA_DIR/CIVTOT, TOTENGINE_DATA_DIR/CIVMGE; ~/totengine-data/<name>;
the directory beside the other edition's root. Nothing falls back from one edition
to the other. When a root is not found, well-known locations are inspected and
reported as hints; they are never used without the variable or the flag.

Exit status: 0 when every requested edition resolved to a root with its
executables; 1 when one is missing, of the wrong edition or incomplete (2 for a
usage error). An unrecognized executable is reported, and fails only with
--strict. Paths are absolute on the terminal; --out records each root by its
directory name only, so the record can be committed.
"""
import argparse
import datetime
import fnmatch
import hashlib
import json
import os
import re
import struct
import sys
from pathlib import Path

SCHEMA = 'totengine-install-inventory/1'
EDITIONS = ('tot', 'mge')
ENV_HOME = {'tot': 'CIVTOT_HOME', 'mge': 'CIVMGE_HOME'}
DIR_NAME = {'tot': 'CIVTOT', 'mge': 'CIVMGE'}
DATA_DIR_ENV = 'TOTENGINE_DATA_DIR'

TOT_GAME_TYPES = ('original', 'extendedoriginal', 'fantasy', 'scifi')
ROOT_TEXT = ('rules.txt', 'game.txt', 'labels.txt', 'describe.txt', 'city.txt', 'menu.txt',
             'pedia.txt', 'council0.txt', 'council1.txt', 'council2.txt', 'macro.txt',
             'mapmenu.txt', 'tutorial.txt', 'advice.txt', 'events.txt', 'leaders.txt',
             'herald.txt', 'misc.txt', 'help.txt', 'citypref.txt')
ART = ('cities.gif', 'city.gif', 'icons.gif', 'people.gif', 'terrain1.gif', 'terrain2.gif',
       'units.gif', 'pattern.gif', 'scredits.gif', 'editor*.gif', 'hicolor.bmp')
LIBRARIES = ('tiles.dll', 'civ2art.dll', 'intro.dll', 'wonder.dll', 'xdaemon.dll',
             'timerdll.dll', 'cv.dll', 'mk.dll', 'pv.dll', 'ss.dll', 'totpp.dll', 'lua.dll',
             'totlauncher.exe', 'civ2map.exe')

# What each edition looks like. Names are matched without regard to case.
PROFILES = {
    'tot': {
        'executables': (('civ2.bak', 'original'), ('civ2.exe', 'runtime')),
        'required': ('civ2.bak', 'civ2.exe', 'tiles.dll', 'rules.txt', 'game.txt', 'labels.txt',
                     'terrain1.gif', 'units.gif', 'original'),
        # The root and every built-in game type carry their own rule and text files.
        'game_types': TOT_GAME_TYPES + ('midgard', 'fallrome'),
        'config': ('civ2.dat',),
        'data': ART + ('*.mp',) + LIBRARIES,
        'markers': ('totpp.dll', 'totpp.ini', 'lua.dll', 'cv.dll', 'extendedoriginal', 'fantasy',
                    'scifi', 'midgard'),
    },
    'mge': {
        'executables': (('civ2.exe', 'runtime'), ('civ2map.exe', 'editor')),
        'required': ('civ2.exe', 'tiles.dll', 'civ2art.dll', 'rules.txt', 'game.txt',
                     'labels.txt', 'terrain1.gif', 'units.gif'),
        'game_types': (),
        'config': ('civ2.dat',),
        'data': ART + ('*.mp', 'rome.scn', 'wwii.scn', 'tutorial.sav') + LIBRARIES,
        'markers': ('civ2map.exe', 'rome.scn', 'wwii.scn', 'readmev13.txt', 'tutorial.sav'),
    },
}

# Known builds, by the SHA-256 of the whole file. Only a file whose hash is listed
# here is reported "recognized"; anything else is described by its facts. The
# entries were printed by --fingerprint from the installations of 2026-12-24.
KNOWN_BUILDS = [
    dict(sha256='f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14',
         edition='tot', build='tot-1.1-original', role='original', size=2119680,
         linked='1999-09-21T17:13:42Z', version='1.1.0  Test of Time  07-Sep-99',
         label='Test of Time 1.1, unpatched'),
    dict(sha256='dbbd24d8b72fd1ac56d81adf3a16273affc6ae3294dd5ad4a2c59d4d781c00b4',
         edition='tot', build='tot-1.1-totpp-loader', role='patched-runtime', size=2120192,
         linked='1999-09-21T17:13:42Z', version='1.1.0  Test of Time  07-Sep-99',
         label='Test of Time 1.1 with the ToTPP loader section'),
    dict(sha256='fc8af1925b0963530d8cfdf5f258f72c1d558818b2ff56040ec1478a8cf40c6b',
         edition='mge', build='mge-5.4.0f-patch3', role='patched-runtime', size=2489344,
         linked='1999-04-08T18:33:52Z', version='5.4.0f Multiplayer 26-March-99', patch='3',
         label='Multiplayer Gold Edition 5.4.0f, Patch 3 (the official 1.3 patch)'),
    dict(sha256='f5196e31a6bc1331e503064b38feafc1353141735650079d90f95079edb04c40',
         edition='mge', build='mge-5.2.5f-disc', role='original', size=1970688,
         linked='1998-11-16T21:31:32Z', version='5.2.5f Multiplayer 16-November-98',
         label='Multiplayer Gold Edition 5.2.5f, as shipped on the disc (unpatched)'),
    dict(sha256='32b0b137177515e6fd7cb3a3281c52de8acd6097d73641088f4c9b26db43d31b',
         edition='mge', build='mge-civ2map-patch3', role='editor', size=2487296,
         linked='1999-01-28T22:05:07Z', version='5.3.0f Multiplayer 1-February-99',
         label='Multiplayer Gold Edition Civ2Map.exe (editor), installed with Patch 3'),
    dict(sha256='ae941b36e080cb076c358a64c2203404a2cca869ff733794a7df902289c8f8b3',
         edition='mge', build='mge-civ2map-disc', role='editor', size=2449408,
         linked='1998-11-02T17:19:21Z', version='5.0.0 Multiplayer 2-November-98',
         label='Multiplayer Gold Edition Civ2Map.exe (editor), as shipped on the disc'),
]

# What OpenCiv2 Cleanroom names as its target, for the comparison the tool reports.
CLEANROOM_TARGET = dict(version='5.4.0f Multiplayer 26-March-99', patch='3',
                        executable_sha256='edd3cead9eb76eeb49cb29a23029e7717807b626a1c88addf4c3432a21120c5c',
                        source='PeterJohnson/openciv2-cleanroom b7b57c01, docs/algorithms')

# Well-known locations, inspected for hints only.
HINT_SUFFIXES = {
    'tot': ('CIVTOT', 'games/CIVTOT', 'Games/CIVTOT', 'totengine-private/CIVTOT'),
    'mge': ('CIVMGE', 'Games/civ2mge', 'games/civ2mge', 'Games/CIVMGE', 'Civ2', 'civ2'),
}
VERSION_PATTERNS = (
    ('tot', re.compile(rb'(\d\.\d\.\d\x20{1,6}Test of Time\x20{1,6}\d{1,2}-[A-Za-z]{3}-\d{2})')),
    ('mge', re.compile(rb'(\d\.\d\.\d[a-z]?\x20+Multiplayer\x20+\d{1,2}-[A-Za-z]+-\d{2})')),
)
PATCH_PATTERN = re.compile(rb'Patch\x20+(\d+)\x00')
MACHINES = {0x14c: 'x86', 0x8664: 'x64', 0x1c0: 'arm', 0xaa64: 'arm64'}
SUBSYSTEMS = {1: 'native', 2: 'windows-gui', 3: 'windows-console'}
VOLATILE_SUFFIXES = ('.sav', '.log')
# Windows data drives as WSL mounts; inspected for hints only.
DRIVE_BASES = tuple('/mnt/%s/%s' % (drive, sub) for drive in ('c', 'd') for sub in ('', 'games', 'Games'))


class PeError(Exception):
    """The image could not be read at the point named."""


def _u16(b, o):
    if o + 2 > len(b):
        raise PeError('truncated')
    return struct.unpack_from('<H', b, o)[0]


def _u32(b, o):
    if o + 4 > len(b):
        raise PeError('truncated')
    return struct.unpack_from('<I', b, o)[0]


def _align4(n):
    return (n + 3) & ~3


def _sha256(data):
    return hashlib.sha256(data).hexdigest()


def file_sha256(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for block in iter(lambda: f.read(1 << 20), b''):
            h.update(block)
    return h.hexdigest()


def parse_version_info(b, start, size):
    """The fixed versions and StringFileInfo strings of a VS_VERSION_INFO blob."""
    out = {'file_version': None, 'product_version': None, 'strings': {}, 'translations': []}
    end = min(len(b), start + size)

    def node(o):
        if o + 6 > end:
            raise PeError('truncated version node')
        wlen, vlen, vtype = struct.unpack_from('<HHH', b, o)
        if wlen < 6 or o + wlen > end:
            raise PeError('bad version node length')
        k = o + 6
        while k + 2 <= o + wlen and b[k:k + 2] != b'\0\0':
            k += 2
        key = b[o + 6:k].decode('utf-16le', 'replace')
        vstart = _align4(k + 2)
        nbytes = 2 * vlen if vtype else vlen
        value = b[vstart:min(vstart + nbytes, end)]
        return wlen, vlen, vtype, key, value, _align4(vstart + nbytes)

    def walk(o, depth, path):
        wlen, vlen, vtype, key, value, child = node(o)
        low = key.lower().replace(' ', '').replace('_', '')
        if low == 'vsversioninfo' and vtype == 0 and len(value) >= 24 and _u32(value, 0) == 0xfeef04bd:
            for name, i in (('file_version', 8), ('product_version', 16)):
                ms, ls = _u32(value, i), _u32(value, i + 4)
                out[name] = '%d.%d.%d.%d' % (ms >> 16, ms & 0xffff, ls >> 16, ls & 0xffff)
        elif low == 'translation' and vtype == 0:
            out['translations'] = [list(struct.unpack_from('<HH', value, i))
                                   for i in range(0, len(value) - 3, 4)]
        elif 'stringfileinfo' in path and len(path) > 2:   # a String: text (type 1) or binary
            out['strings'][key] = value.decode('utf-16le', 'replace').split('\0')[0]
        if depth >= 6:
            out['error'] = 'version nodes nested too deeply'
            return
        while child + 6 <= o + wlen:
            wlen2, _, _, _, _, _ = node(child)
            walk(child, depth + 1, path + [low])
            child += _align4(wlen2)

    try:
        walk(start, 0, [])
    except PeError as e:
        out['error'] = str(e)
    return out


def parse_pe(data):
    """Header facts, sections, imports and the version resource of a PE image."""
    pe = {'errors': []}
    try:
        if len(data) < 0x40 or data[:2] != b'MZ':
            raise PeError('not an MZ image')
        off = _u32(data, 0x3c)
        if data[off:off + 4] != b'PE\0\0':
            raise PeError('no PE signature')
        machine, nsec, stamp, _sym, _nsym, optsz, chars = struct.unpack_from('<HHIIIHH', data, off + 4)
        opt = off + 24
        magic = _u16(data, opt)
        if magic not in (0x10b, 0x20b):
            raise PeError('optional header magic 0x%x' % magic)
        if nsec > 96 or optsz < 2:
            raise PeError('implausible section table')
        pe['machine'] = MACHINES.get(machine, '0x%x' % machine)
        pe['image_base'] = '0x%x' % _u32(data, opt + 28 if magic == 0x10b else opt + 24)
        pe['is_dll'] = bool(chars & 0x2000)
        pe['linked'] = (datetime.datetime.fromtimestamp(stamp, datetime.timezone.utc)
                        .strftime('%Y-%m-%dT%H:%M:%SZ')) if 0 < stamp < 0x7fffffff else None
        pe['entry_point'] = '0x%x' % _u32(data, opt + 16)
        pe['image_size'] = _u32(data, opt + 56)
        pe['subsystem'] = SUBSYSTEMS.get(_u16(data, opt + 68), str(_u16(data, opt + 68)))
        headers_size = _u32(data, opt + 60)
        dirs = opt + (96 if magic == 0x10b else 112)
        ndirs = min(_u32(data, dirs - 4), 16)
        sections = section_table(data)
        pe['sections'] = [s[0] for s in sections]
        pe['overlay_bytes'] = max(0, len(data) - max([s[3] + s[4] for s in sections] or [0]))

        def to_offset(rva):
            if rva < headers_size:
                return rva
            for _name, va, vsz, rptr, rsz in sections:
                if va <= rva < va + max(vsz, rsz):
                    o = rptr + (rva - va)
                    if o < len(data):
                        return o
            raise PeError('unmapped address 0x%x' % rva)

        pe['text_sha256'] = None
        for name, _va, _vsz, rptr, rsz in sections:
            if name == '.text' and rptr + rsz <= len(data):
                pe['text_sha256'] = _sha256(data[rptr:rptr + rsz])

        imports = []
        imp = _u32(data, dirs + 8) if ndirs > 1 else 0
        if imp:
            o = to_offset(imp)
            for _ in range(512):
                ilt, _ts, _fc, name_rva, iat = struct.unpack_from('<IIIII', data, o)
                if not (ilt or name_rva or iat):
                    break
                no = to_offset(name_rva)
                imports.append(data[no:data.find(b'\0', no)].decode('latin1'))
                o += 20
        pe['imports'] = imports
        res = _u32(data, dirs + 16) if ndirs > 2 else 0
        pe['version_info'] = None
        if res:
            def walk_dir(rva, version, depth):
                """RT_VERSION (16) under the root, through however many levels it is nested."""
                o = to_offset(rva)
                nname, nid = struct.unpack_from('<HH', data, o + 12)
                for i in range(nname + nid):
                    nm, ofs = struct.unpack_from('<II', data, o + 16 + 8 * i)
                    here = version or (depth == 0 and (nm & 0x7fffffff) == 16)
                    if ofs & 0x80000000:   # a subdirectory: an offset from the resource root
                        walk_dir(res + (ofs & 0x7fffffff), here, depth + 1)
                    elif here:             # a data entry: OffsetToData, Size, CodePage, Reserved
                        drva, dsz, _cp, _rv = struct.unpack_from('<IIII', data, to_offset(res + ofs))
                        pe['version_info'] = parse_version_info(data, to_offset(drva), dsz)
            walk_dir(res, False, 0)
    except (PeError, struct.error) as e:
        pe['errors'].append(str(e))
    return pe


def section_table(data):
    """(name, virtual address, virtual size, raw offset, raw size) per section."""
    off = _u32(data, 0x3c)
    table = []
    so = off + 24 + _u16(data, off + 20)
    for _ in range(_u16(data, off + 6)):
        if so + 40 > len(data):
            raise PeError('truncated section table')
        name = data[so:so + 8].rstrip(b'\0').decode('latin1')
        vsz, va, rsz, rptr = struct.unpack_from('<IIII', data, so + 8)
        table.append((name, va, vsz, rptr, rsz))
        so += 40
    return table


def embedded_versions(data, sections, image_base=0):
    """Version and patch strings the executable carries, and where."""
    found = []
    for edition, pattern in VERSION_PATTERNS:
        for m in pattern.finditer(data):
            va = next((image_base + va0 + m.start(1) - rptr for _n, va0, _v, rptr, rsz in sections
                       if rptr <= m.start(1) < rptr + rsz), None)
            item = {'edition': edition, 'string': m.group(1).decode('ascii').replace('\x20', ' '),
                    'offset': '0x%x' % m.start(1), 'va': None if va is None else '0x%x' % va}
            after = PATCH_PATTERN.search(data, m.end(1), min(len(data), m.end(1) + 48))
            if after:
                item['patch'] = after.group(1).decode('ascii')
            found.append(item)
    return found


def identify(path):
    """Facts and identity of one executable file."""
    path = Path(path)
    with open(path, 'rb') as f:
        data = f.read()
    pe = parse_pe(data)
    sections = section_table(data) if not pe['errors'] else []
    item = {'file': path.name, 'path': str(path), 'size': len(data), 'sha256': _sha256(data),
            'pe': pe, 'embedded_versions': embedded_versions(
                data, sections, int(pe.get('image_base', '0'), 16)) if sections else []}
    known = next((k for k in KNOWN_BUILDS if k['sha256'] == item['sha256']), None)
    strings = [v['string'] for v in item['embedded_versions']]
    evidence = []
    if known:
        item.update(identity='recognized', build=known['build'], label=known['label'],
                    role=known['role'], edition=known['edition'])
        evidence.append('whole-file SHA-256 is in the fingerprint table')
        if known['version']:
            where = [v['va'] or v['offset'] for v in item['embedded_versions'] if v['string'] == known['version']]
            if where:
                evidence.append('embedded version string "%s" at %s' % (known['version'], ', '.join(where)))
            else:
                evidence.append('embedded version string NOT found (the record expects "%s"): '
                                'the fingerprint entry is wrong' % known['version'])
    else:
        for v in item['embedded_versions']:
            evidence.append('embedded version string "%s" at %s%s' % (
                v['string'], v['va'] or v['offset'], ', patch %s' % v['patch'] if 'patch' in v else ''))
        votes = sorted({v['edition'] for v in item['embedded_versions']})
        if not votes:
            if b'Test of Time' in data:
                votes, why = ['tot'], 'carries the text "Test of Time"'
            elif b'Multiplayer' in data:
                votes, why = ['mge'], 'carries the text "Multiplayer"'
            else:
                why = 'no version text'
            evidence.append(why)
        evidence.append('whole-file SHA-256 is not in the fingerprint table')
        item.update(identity='unrecognized', build=None, label=None, role=None,
                    edition=votes[0] if len(votes) == 1 else None)
    imports = [i.lower() for i in pe.get('imports', [])]
    if 'totpp.dll' in imports:
        evidence.append('imports TOTPP.dll')
    entry = int(pe['entry_point'], 16) if pe.get('entry_point') else 0
    code = [n for n, va, vsz, rptr, rsz in sections if n in ('.text', 'ASMGRAF', 'CODE')
            and va <= entry < va + max(vsz, rsz)]
    if sections and not code:
        evidence.append('entry point lies outside the code sections')
    item['evidence'] = evidence
    return item


def compare_runtime(original, runtime):
    """How the runtime executable relates to the original beside it (a patch study)."""
    with open(original['path'], 'rb') as f:
        da = f.read()
    with open(runtime['path'], 'rb') as f:
        db = f.read()
    common = min(len(da), len(db))
    differing = sum(1 for i in range(common) if da[i] != db[i])
    code = 0
    for name, _va, _vsz, rptr, rsz in section_table(da):
        if name == '.text':
            code = sum(1 for i in range(rptr, min(rptr + rsz, common)) if da[i] != db[i])
    return {'original': original['file'], 'runtime': runtime['file'],
            'code_identical': code == 0 and original['pe']['text_sha256'] is not None,
            'same_link_time': original['pe']['linked'] == runtime['pe']['linked'],
            'code_bytes_differing': code, 'bytes_differing_elsewhere': differing - code,
            'bytes_appended': len(db) - len(da)}


def index_directory(root):
    """Lower-case name -> path, for the entries directly in root."""
    return {p.name.lower(): p for p in root.iterdir()}


def digest_files(specs, index):
    """(digest, files): SHA-256 over "name  sha256" lines; no path, no timestamps."""
    files = {}
    for low in sorted({n for spec in specs for n in fnmatch.filter(index, spec.lower())}):
        if index[low].is_file():
            files[low] = {'size': index[low].stat().st_size, 'sha256': file_sha256(index[low])}
            if low.endswith(('.dll', '.exe')):   # the version resource, when the library has one
                with open(index[low], 'rb') as f:
                    info = parse_pe(f.read()).get('version_info')
                if info:
                    files[low]['version'] = info['strings'].get('FileVersion') or info['file_version']
    text = ''.join('%s  %s\n' % (n, files[n]['sha256']) for n in sorted(files))
    return _sha256(text.encode('ascii')), files


def rule_sets(edition, index):
    """The root's rule and text files, and each built-in ToT game type's own."""
    folders = [('.', index)]
    for game_type in TOT_GAME_TYPES if edition == 'tot' else ():
        sub = index.get(game_type)
        if sub and sub.is_dir():
            folders.append((game_type, {p.name.lower(): p for p in sub.iterdir()}))
    specs = ROOT_TEXT + (('totpp.ini',) if edition == 'tot' else ())
    sets = {}
    for name, files in folders:
        digest, found = digest_files(specs, files)
        sets[name] = {'sha256': digest, 'files': found}
    combined = ''.join('%s %s\n' % (n, sets[n]['sha256']) for n in sorted(sets))
    return sets, _sha256(combined.encode('ascii'))


def scenario_overrides(root, edition, index):
    """Directories up to two levels down with a Rules.txt of their own."""
    skip = set(PROFILES[edition]['game_types'])
    found = []

    def look(path, label):
        try:
            entries = {c.name.lower() for c in path.iterdir()}
        except OSError:
            return
        if 'rules.txt' in entries:
            found.append({'name': label, 'events': 'events.txt' in entries,
                          'game_txt': 'game.txt' in entries})

    for low, p in sorted(index.items()):
        if not p.is_dir() or low in skip or low.startswith('.'):
            continue
        look(p, p.name)
        if low == 'scenario':
            for sub in sorted(p.iterdir()):
                if sub.is_dir():
                    look(sub, '%s/%s' % (p.name, sub.name))
    return found


def inventory_root(root, edition=None, index=None):
    """Everything known about one installation root."""
    root = Path(os.path.abspath(root))
    index = index if index is not None else index_directory(root)
    result = {'root': str(root), 'root_name': root.name, 'status': 'ok', 'warnings': [],
              'notes': [], 'executables': {}, 'requested_edition': edition}
    votes = {}
    for name in ('civ2.bak', 'civ2.exe', 'civ2map.exe'):
        path = index.get(name)
        if not (path and path.is_file()):
            continue
        if path.stat().st_size > 64 * 1024 * 1024:
            result['warnings'].append('%s is too large to be a game executable; skipped' % path.name)
            continue
        item = identify(path)
        result['executables'][path.name] = item
        if item.get('edition'):
            votes.setdefault(item['edition'], []).append(path.name)
    markers = {e: [m for m in PROFILES[e]['markers'] if m in index] for e in EDITIONS}
    if len(votes) == 1:
        detected, basis = next(iter(votes)), 'executables'
    elif len(votes) > 1:
        detected, basis = 'mixed', 'executables'
    elif markers['tot'] and not markers['mge']:
        detected, basis = 'tot', 'file names'
    elif markers['mge'] and not markers['tot']:
        detected, basis = 'mge', 'file names'
    else:
        detected, basis = 'unknown', 'nothing distinctive'
    result.update(edition_detected=detected, detection_basis=basis, executable_votes=votes,
                  markers={e: markers[e] for e in EDITIONS if markers[e]})
    if detected == 'mixed':
        result['status'] = 'mismatch'
        result['notes'].append('files of both editions are in this root: %s' % ', '.join(
            '%s (%s)' % (n, e) for e, ns in sorted(votes.items()) for n in ns))
        return result
    if edition and detected != edition:
        result['status'] = 'mismatch'
        if detected in EDITIONS:
            result['notes'].append('this root holds %s, not %s' % (detected, edition))
        return result
    edition = edition or detected
    if edition not in EDITIONS:
        result['status'] = 'unknown'
        result['notes'].append('no executable or file name identifies the edition')
        return result
    result['edition'] = edition
    missing = [n for n in PROFILES[edition]['required'] if n not in index]
    if missing:
        result.update(status='incomplete', missing_required=missing)
    sets, digest = rule_sets(edition, index)
    result['rule_sets'], result['rules_sha256'] = sets, digest
    _d, result['data_files'] = digest_files(PROFILES[edition]['data'], index)
    _d, result['config_files'] = digest_files(PROFILES[edition]['config'], index)
    result['runtime_written_files'] = sorted(n for n in index if n.endswith(VOLATILE_SUFFIXES))
    result['scenario_overrides'] = scenario_overrides(root, edition, index)
    if edition == 'tot' and 'totpp.dll' in index and 'totpp.ini' not in index:
        result['warnings'].append('TOTPP.dll without TOTPP.ini: the patch runs with its defaults')
    exes = result['executables']
    if edition == 'tot' and 'civ2.bak' in exes and 'civ2.exe' in exes \
            and not exes['civ2.bak']['pe']['errors'] and not exes['civ2.exe']['pe']['errors']:
        result['runtime_patch'] = compare_runtime(exes['civ2.bak'], exes['civ2.exe'])
        if not result['runtime_patch']['code_identical']:
            result['warnings'].append('the code of civ2.exe differs from civ2.bak: not the ToTPP '
                                      'loader alone, or civ2.bak is not this runtime\'s original')
    if edition == 'mge':
        cleanroom_comparison(result)
    return result


def cleanroom_comparison(result):
    """How the runtime executable stands against OpenCiv2 Cleanroom's named target."""
    runtime = result['executables'].get('civ2.exe')
    if not runtime:
        return
    t = CLEANROOM_TARGET
    strings = [v['string'] for v in runtime['embedded_versions']]
    patches = [v.get('patch') for v in runtime['embedded_versions']]
    result['cleanroom_target'] = {
        'target': 'OpenCiv2 Cleanroom names MGE "%s", patch %s' % (t['version'], t['patch']),
        'target_source': t['source'], 'target_executable_sha256': t['executable_sha256'],
        'version_string_matches': t['version'] in strings,
        'patch_level_matches': t['patch'] in patches,
        'executable_sha256_matches': runtime['sha256'] == t['executable_sha256']}


def home_dir(env):
    """The home directory of the environment consulted, for tests that bring their own."""
    return os.path.expanduser(env.get('HOME') or '~')


def resolve(edition, env, other):
    """(root or None, how it was found): the other edition's (root, source) helps once."""
    home = env.get(ENV_HOME[edition])
    if home:
        return os.path.abspath(os.path.expanduser(home)), ENV_HOME[edition]
    data = env.get(DATA_DIR_ENV)
    if data:
        base = os.path.expanduser(data)
        candidate, source = os.path.join(base, DIR_NAME[edition]), DATA_DIR_ENV
    else:
        base = os.path.join(home_dir(env), 'totengine-data')
        candidate, source = os.path.join(base, DIR_NAME[edition]), 'default data directory'
    if os.path.isdir(candidate):
        return candidate, source
    if other and other[0] and os.path.basename(other[0]) == DIR_NAME['tot' if edition == 'mge' else 'mge']:
        sibling = os.path.join(os.path.dirname(other[0]), DIR_NAME[edition])
        if os.path.isdir(sibling):
            return sibling, 'beside %s' % os.path.basename(other[0])
    return None, None


def hints(edition, env):
    """Well-known locations that hold an installation of this edition (never used silently)."""
    found, seen = [], set()
    home = home_dir(env)
    candidates = [os.path.expanduser(env['CIV2_GAME'])] if env.get('CIV2_GAME') else []
    for base in (home, os.path.join(home, 'totengine-private')) + DRIVE_BASES:
        candidates += [os.path.join(base, suffix) for suffix in HINT_SUFFIXES[edition]]
    for path in candidates:
        if not os.path.isdir(path):
            continue
        try:
            identity = os.stat(path)[:2]   # one directory listed once on a case-insensitive disk
        except OSError:
            continue
        if identity in seen:
            continue
        seen.add(identity)
        try:
            info = inventory_root(path, edition)
        except (OSError, PeError):
            continue
        if info.get('edition') == edition:
            found.append(info)
    return found


def collect(editions, roots, env, strict, label=None):
    """The report: per edition, the roots inventoried for it; duplicates across roots."""
    report = {'schema': SCHEMA, 'editions': {e: [] for e in EDITIONS}, 'duplicates': []}
    found = {}
    for edition in editions:
        if roots:
            continue
        path, source = resolve(edition, env, found.get('mge' if edition == 'tot' else 'tot'))
        if path is None:
            report['editions'][edition].append({'status': 'missing', 'requested_edition': edition,
                                                 'root': None, 'hints': hints(edition, env)})
            continue
        found[edition] = (path, source)
        try:
            info = inventory_root(path, edition)
        except OSError as e:
            info = {'status': 'invalid', 'root': path, 'requested_edition': edition, 'notes': [str(e)]}
        info['source'] = source
        report['editions'][edition].append(info)
    if roots:
        for root in roots:
            try:
                info = inventory_root(root, editions[0] if len(editions) == 1 else None)
            except OSError as e:
                info = {'status': 'invalid', 'root': root, 'requested_edition': editions[0] if len(editions) == 1 else None,
                        'notes': [str(e)]}
            key = info.get('requested_edition') or info.get('edition_detected')
            report['editions'].setdefault(key if key in EDITIONS else 'unknown', []).append(info)
            if label:
                info['label'] = label
    by_hash = {}
    for infos in report['editions'].values():
        for info in infos:
            for name, item in info.get('executables', {}).items():
                by_hash.setdefault((name, item['sha256']), []).append(info['root'])
    report['duplicates'] = [{'file': n, 'sha256': h, 'roots': r}
                            for (n, h), r in by_hash.items() if len(r) > 1]
    ok = True
    for key, infos in report['editions'].items():
        for info in infos:
            good = info.get('status') == 'ok' and info.get('edition') in EDITIONS
            if good and key != 'unknown' and info['edition'] != key:
                good = False
            if good and strict and any(e['identity'] != 'recognized'
                                       for e in info.get('executables', {}).values()):
                good = False
                info.setdefault('warnings', []).append('unrecognized executable under --strict')
            info['ok'] = good
            if key != 'unknown' or roots:
                ok = ok and good
    report['ok'] = ok
    return report, 0 if ok else 1


def describe_exe(item):
    yield '  %s  %s  %d B  %s' % (item['file'], item['sha256'][:16], item['size'],
                                  item.get('label') or 'UNRECOGNIZED')
    for line in item['evidence']:
        yield '      %s' % line
    pe = item['pe']
    if pe['errors']:
        yield '      PE unreadable: %s' % '; '.join(pe['errors'])
    else:
        yield '      PE %s, linked %s, entry %s, %d sections, imports %s' % (
            pe['machine'], pe['linked'], pe['entry_point'], len(pe['sections']),
            ', '.join(pe['imports']) or 'none')


def describe(info):
    yield '%s: %s%s' % (info.get('edition') or info.get('requested_edition') or 'unknown',
                        info.get('status'), '  (from %s)' % info['source'] if info.get('source') else '')
    if info.get('root'):
        yield '  root: %s' % info['root']
    for note in info.get('notes', []):
        yield '  note: %s' % note
    if info.get('status') == 'missing':
        edition = info['requested_edition']
        if info.get('hints'):
            yield '  not selected; possible roots (set %s or pass --root):' % ENV_HOME[edition]
            for h in info['hints']:
                item = (h['executables'].get('civ2.bak') if edition == 'tot' else None) \
                    or h['executables'].get('civ2.exe') or {}
                yield '    %s  %s' % (h['root'], item.get('label') or item.get('sha256', '')[:16])
        else:
            yield '  no root found. Set %s, or restore it with: bash tools/cloud_setup.sh %s' % (
                ENV_HOME[edition], 'mge' if edition == 'mge' else '')
        return
    if 'edition_detected' in info:
        yield '  edition detected: %s (by %s)' % (info['edition_detected'], info['detection_basis'])
    for item in sorted(info.get('executables', {}).values(), key=lambda i: i['file']):
        yield from describe_exe(item)
    patch = info.get('runtime_patch')
    if patch:
        yield '  runtime patch: %s; %d bytes appended, %d header bytes differ, %d code bytes differ' % (
            'the code equals %s byte for byte' % patch['original'] if patch['code_identical']
            else 'the code DIFFERS from %s' % patch['original'],
            patch['bytes_appended'], patch['bytes_differing_elsewhere'], patch['code_bytes_differing'])
    if info.get('missing_required'):
        yield '  missing: %s' % ', '.join(info['missing_required'])
    if 'rules_sha256' in info:
        data = sorted(info['data_files'])
        yield '  rules: %s  (%s)' % (info['rules_sha256'][:16], ', '.join(sorted(info['rule_sets'])))
        yield '  data:  %d files (%s%s)' % (len(data), ', '.join(data[:8]), ', ...' if len(data) > 8 else '')
        yield '  scenario rule overrides: %d' % len(info['scenario_overrides'])
    target = info.get('cleanroom_target')
    if target:
        yield '  %s' % target['target']
        yield '      version string %s, patch level %s, executable hash %s' % tuple(
            'matches' if target[k] else 'DIFFERS' for k in ('version_string_matches',
                                                            'patch_level_matches',
                                                            'executable_sha256_matches'))
    for warning in info.get('warnings', []):
        yield '  warning: %s' % warning


def print_report(report):
    for key in EDITIONS + ('unknown',):
        for info in report['editions'].get(key, []):
            yield from describe(info)
    for dup in report['duplicates']:
        yield 'duplicate: %s %s in %s' % (dup['file'], dup['sha256'][:16], ', '.join(dup['roots']))


def fingerprint(path):
    """A KNOWN_BUILDS entry for a file, to extend the table from a new installation."""
    item = identify(path)
    known = next((k for k in KNOWN_BUILDS if k['sha256'] == item['sha256']), None)
    if known:
        return 'already in KNOWN_BUILDS as %s' % known['build']
    version = item['embedded_versions'][0]['string'] if item['embedded_versions'] else None
    return ("    dict(sha256='%s',\n         edition=?, build='?', role='?', size=%d,\n"
            "         linked='%s', version=%s),\n" % (
                item['sha256'], item['size'], item['pe'].get('linked'),
                "'%s'" % version if version else 'None'))


def redact(report):
    """A copy with every root reduced to its directory name, for a committed record."""
    record = json.loads(json.dumps(report))
    for infos in record['editions'].values():
        for info in infos:
            if info.get('root'):
                info['root'] = info.get('label') or info.get('root_name') or os.path.basename(info['root'])
            info.pop('hints', None)   # where other installations happen to be is this machine's business
            for item in info.get('executables', {}).values():
                item.pop('path', None)
    record['duplicates'] = [dict(d, roots=[os.path.basename(r) for r in d['roots']])
                            for d in record['duplicates']]
    return record


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--edition', choices=EDITIONS, help='one edition; default: both')
    ap.add_argument('--all', action='store_true', help='every edition (the default)')
    ap.add_argument('--root', action='append', help='inventory this directory instead of resolving')
    ap.add_argument('--json', action='store_true', help='machine-readable output')
    ap.add_argument('--out', help='also write the JSON record here (roots by directory name only)')
    ap.add_argument('--strict', action='store_true', help='fail on an unrecognized executable')
    ap.add_argument('--fingerprint', metavar='FILE', help='print a table entry for this executable')
    ap.add_argument('--label', help='with one --root: the name the --out record gives it')
    args = ap.parse_args(argv)
    if args.fingerprint:
        print(fingerprint(os.path.abspath(os.path.expanduser(args.fingerprint))))
        return 0
    if args.all and args.edition:
        ap.error('--all and --edition are alternatives')
    roots = [os.path.abspath(os.path.expanduser(r)) for r in (args.root or [])]
    if args.label and len(roots) != 1:
        ap.error('--label names one --root')
    report, status = collect([args.edition] if args.edition else list(EDITIONS), roots,
                             dict(os.environ), args.strict, args.label)
    if args.out:
        with open(args.out, 'w', encoding='utf-8') as f:
            json.dump(redact(report), f, indent=2, sort_keys=True)
            f.write('\n')
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    else:
        for line in print_report(report):
            print(line)
    return status


if __name__ == '__main__':
    sys.exit(main())
