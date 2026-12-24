"""Synthetic-fixture tests for tools/install_inventory.py (#789). No original file is used."""
import contextlib
import hashlib
import io
import json
import os
import shutil
import struct
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import install_inventory as inv

TOT_VERSION = b'1.1.0  Test of Time  07-Sep-99'
MGE_VERSION = b'5.4.0f Multiplayer 26-March-99\x00\x00Patch 3\x00'
MGE_DISC_VERSION = b'5.2.5f Multiplayer 16-November-98'
CODE = b'\x90' * 300
ALIGN = 0x200


def _pad(b, n=4):
    return b + b'\x00' * (-len(b) % n)


def version_blob(strings=(('FileVersion', '1.2.3.4'), ('ProductName', 'Synthetic'))):
    """A VS_VERSION_INFO resource: fixed versions, one string table, one translation."""

    def node(key, value, kind, children=b''):
        body = _pad(struct.pack('<HHH', 0, len(value) if kind == 0 else len(value) // 2, kind)
                    + key.encode('utf-16le') + b'\0\0') + _pad(value) + children
        return struct.pack('<H', len(body)) + body[2:]

    fixed = struct.pack('<13I', 0xfeef04bd, 0x10000, 0x00010002, 0x00030004, 0x00050006, 0x00070008,
                        0x3f, 0, 0x40004, 1, 0, 0, 0)
    # String values are text (type 1, a length in characters); the last is sent as binary.
    table = node('040904b0', b'', 1, b''.join(
        node(k, v.encode('utf-16le') + b'\0\0', 0 if i == len(strings) - 1 else 1)
        for i, (k, v) in enumerate(strings)))
    info = node('StringFileInfo', b'', 1, table)
    var = node('VarFileInfo', b'', 1, node('Translation', struct.pack('<HH', 0x409, 0x4b0), 0))
    return node('VS_VERSION_INFO', fixed, 0, info + var)


def build_pe(code=CODE, data=b'', imports=('KERNEL32.dll',), version=None, patch=None,
             version_info=None, extra_section=None, stamp=0x37e88526, machine=0x14c,
             entry_in_extra=False, is_dll=False):
    """A small, valid PE32 image for the tests."""
    if version:
        data = data + version + b'\x00' + (patch + b'\x00' if patch else b'')
    imports = tuple(d.encode('ascii') for d in imports)
    sections = [('.text', code, 0x60000020)]
    if data:
        sections.append(('.data', data, 0xc0000040))
    if imports:
        sections.append(('.idata', b'', 0xc0000040))
    if version_info is not None:
        sections.append(('.rsrc', b'', 0x40000040))
    if extra_section:
        sections.append((extra_section, b'\xcc' * 16, 0x60000020))
    base, headers = 0x400000, ALIGN
    vas = [ALIGN * (i + 1) for i in range(len(sections))]
    raws = [headers + ALIGN * i for i in range(len(sections))]
    import_rva = resource_rva = 0
    for i, (name, _content, _chars) in enumerate(sections):
        if name == '.idata':
            n = len(imports)
            iat_off = 20 * (n + 1)
            names_off = iat_off + 8 * n
            name_rvas, running = [], names_off
            for dll in imports:   # Hint/Name: a two-byte hint, then the name
                name_rvas.append(vas[i] + running + 2)
                running += 2 + len(dll) + 1
            blob = b''.join(struct.pack('<IIIII', 0, 0, 0, r, vas[i] + iat_off + 8 * k)
                            for k, r in enumerate(name_rvas)) + b'\x00' * 20
            blob += b''.join(struct.pack('<II', r, 0) for r in name_rvas)
            for dll in imports:
                blob += b'\0\0' + dll + b'\x00'
            sections[i] = (name, blob, 0xc0000040)
            import_rva = vas[i]
        if name == '.rsrc':
            body = version_blob(version_info) if version_info else version_blob()
            off = 88   # three 24-byte directory levels, then a 16-byte data entry
            dirhdr = lambda n: struct.pack('<IIHHHH', 0, 0, 0, 0, 0, n)   # 16 bytes
            blob = (dirhdr(1) + struct.pack('<II', 16, 0x80000000 | 24)
                    + dirhdr(1) + struct.pack('<II', 0x409, 0x80000000 | 48)
                    + dirhdr(1) + struct.pack('<II', 0x4b0, 72)
                    + struct.pack('<IIII', vas[i] + off, len(body), 0, 0) + body)
            sections[i] = (name, blob, 0x40000040)
            resource_rva = vas[i]
    entry = ALIGN
    if entry_in_extra:
        entry = vas[len(sections) - 1]
    # The 224-byte PE32 optional header before its sixteen data directories.
    opt = struct.pack('<HBBIIIII', 0x10b, 5, 12, len(code), len(data), 0, entry, ALIGN)
    opt += struct.pack('<IIII', vas[1] if len(vas) > 1 else 0, base, ALIGN, ALIGN)
    opt += struct.pack('<HHHHHHI', 4, 0, 0, 0, 4, 0, 0)
    opt += struct.pack('<IIIHH', ALIGN * (len(sections) + 1), headers, 0, 2, 0)
    opt += struct.pack('<IIIIII', 0x100000, 0x1000, 0x100000, 0x1000, 0, 16)
    dirs = [(0, 0)] * 16
    dirs[1] = (import_rva, 20 * (len(imports) + 1) if imports else 0)
    dirs[2] = (resource_rva, 96 if version_info is not None else 0)
    opt += b''.join(struct.pack('<II', r, s) for r, s in dirs)
    assert len(opt) == 224, len(opt)
    chars = 0x0102 | (0x2000 if is_dll else 0)
    headers_blob = (b'MZ' + b'\x00' * 0x3a + struct.pack('<I', 0x40) + b'PE\x00\x00'
                    + struct.pack('<HHIIIHH', machine, len(sections), stamp, 0, 0, 224, chars) + opt)
    table = b''
    for (name, content, c), va, raw in zip(sections, vas, raws):
        table += (name.encode('ascii').ljust(8, b'\x00')
                  + struct.pack('<IIIIIIHHI', len(content), va, len(content), raw, 0, 0, 0, 0, c))
    out = bytearray(headers_blob + table)
    assert len(out) <= headers, len(out)
    out += b'\x00' * (headers - len(out))
    for (name, content, _c), raw in zip(sections, raws):
        out += b'\x00' * (raw - len(out)) + content
    out += b'\x00' * (-len(out) % ALIGN)   # every section's raw data ends on the file alignment
    return bytes(out)


def append_loader(image, name='totpp', payload=b'\xcc' * 16):
    """The image with one more section and its entry point in it: what ToTPP's patcher
    writes into civ2.exe (the code sections are not touched)."""
    out = bytearray(image)
    off = struct.unpack_from('<I', out, 0x3c)[0]
    nsec = struct.unpack_from('<H', out, off + 6)[0]
    table = off + 24 + struct.unpack_from('<H', out, off + 20)[0] + 40 * nsec
    secs = inv.section_table(image)
    new_va = max(0x1000 * ((va + max(vsz, rsz) + 0xfff) // 0x1000) for _n, va, vsz, _p, rsz in secs)
    raw = 0x200 * ((len(out) + 0x1ff) // 0x200)
    out[table:table + 40] = (name.encode('ascii').ljust(8, b'\x00')
                             + struct.pack('<IIIIIIHHI', len(payload), new_va, len(payload), raw,
                                           0, 0, 0, 0, 0x60000020))
    struct.pack_into('<H', out, off + 6, nsec + 1)
    struct.pack_into('<I', out, off + 24 + 16, new_va)
    out += b'\x00' * (raw - len(out)) + payload
    return bytes(out)


class PeTests(unittest.TestCase):
    def test_facts_imports_and_version_resource(self):
        data = build_pe(imports=('WINMM.dll', 'XDaemon.dll', 'TOTPP.dll'), version=TOT_VERSION,
                        stamp=937934022, version_info={})
        pe = inv.parse_pe(data)
        self.assertEqual(pe['errors'], [])
        self.assertEqual(pe['machine'], 'x86')
        self.assertEqual(pe['linked'], '1999-09-21T17:13:42Z')
        self.assertEqual(pe['subsystem'], 'windows-gui')
        self.assertEqual(pe['sections'], ['.text', '.data', '.idata', '.rsrc'])
        self.assertEqual(pe['imports'], ['WINMM.dll', 'XDaemon.dll', 'TOTPP.dll'])
        self.assertEqual(pe['text_sha256'], hashlib.sha256(CODE).hexdigest())
        self.assertFalse(pe['is_dll'])
        info = pe['version_info']
        self.assertEqual(info['file_version'], '1.2.3.4')
        self.assertEqual(info['product_version'], '5.6.7.8')
        self.assertEqual(info['strings']['FileVersion'], '1.2.3.4')
        self.assertEqual(info['translations'], [[0x409, 0x4b0]])
        found = inv.embedded_versions(data, inv.section_table(data), 0x400000)
        self.assertEqual(found, [{'edition': 'tot', 'string': '1.1.0  Test of Time  07-Sep-99',
                                  'offset': '0x400', 'va': '0x400400'}])   # image base 0x400000 + .data

    def test_patch_string_follows_the_mge_version(self):
        data = build_pe(version=MGE_VERSION)
        found = inv.embedded_versions(data, inv.section_table(data), 0x400000)
        self.assertEqual(found[0]['edition'], 'mge')
        self.assertEqual(found[0]['patch'], '3')
        dll = inv.parse_pe(build_pe(imports=(), is_dll=True, machine=0x8664, stamp=0))
        self.assertTrue(dll['is_dll'])
        self.assertEqual(dll['machine'], 'x64')
        self.assertIsNone(dll['linked'])

    def test_malformed_images_report_their_errors(self):
        self.assertTrue(inv.parse_pe(b'not a program at all')['errors'])
        truncated = build_pe()[:60]
        self.assertTrue(inv.parse_pe(truncated)['errors'])
        bad_section_table = bytearray(build_pe())
        struct.pack_into('<H', bad_section_table, 0x40 + 6, 200)
        self.assertIn('implausible section table', inv.parse_pe(bytes(bad_section_table))['errors'])


class InstallTests(unittest.TestCase):
    """Editions from synthetic trees; the fingerprint table is replaced per test."""

    def setUp(self):
        self.tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.home = self.tmp / 'home'
        self.home.mkdir()
        self.enterContext(mock.patch.dict(os.environ, {'HOME': str(self.home)}, clear=True))
        self.bak = build_pe(version=TOT_VERSION, stamp=937934022,
                            imports=('WINMM.dll', 'XDaemon.dll', 'KERNEL32.dll'))
        self.exe = append_loader(self.bak)
        self.mge = build_pe(version=MGE_VERSION, stamp=923596432)
        self.disc = build_pe(version=MGE_DISC_VERSION, stamp=911251892)
        self.editor = build_pe(version=b'5.3.0f Multiplayer 1-February-99', imports=())
        self.enterContext(mock.patch.object(inv, 'DRIVE_BASES', ()))
        table = []
        for data, edition, build, role, version in (
                (self.bak, 'tot', 'tot-1.1-original', 'original', TOT_VERSION),
                (self.exe, 'tot', 'tot-1.1-totpp-loader', 'patched-runtime', TOT_VERSION),
                (self.mge, 'mge', 'mge-5.4.0f-patch3', 'patched-runtime', MGE_VERSION.split(b'\x00')[0]),
                (self.disc, 'mge', 'mge-5.2.5f-disc', 'original', MGE_DISC_VERSION),
                (self.editor, 'mge', 'mge-civ2map-patch3', 'editor', b'5.3.0f Multiplayer 1-February-99')):
            table.append(dict(sha256=inv._sha256(data), edition=edition, build=build, role=role,
                              size=len(data), linked='', version=version.decode().replace('\x20', ' '),
                              label=build))
        self.enterContext(mock.patch.object(inv, 'KNOWN_BUILDS', table))
        self.enterContext(mock.patch.object(inv, 'CLEANROOM_TARGET', dict(
            inv.CLEANROOM_TARGET, executable_sha256=inv._sha256(self.mge))))

    def write(self, root, rel, data=b'x'):
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        return path

    def make(self, name, edition, **swap):
        root = self.tmp / name
        files = {
            'tot': {'civ2.bak': self.bak, 'civ2.exe': self.exe, 'Tiles.dll': b'tiles-tot',
                    'Rules.txt': b'@COSMIC\n', 'Game.txt': b'@GAME\n', 'Labels.txt': b'@LABELS\n',
                    'Terrain1.gif': b'GIF89a', 'Units.gif': b'GIF89b', 'Original/Rules.txt': b'@COSMIC\n1',
                    'TOTPP.dll': b'totpp', 'TOTPP.ini': b'[TOTPP]\n', 'World.mp': b'map'},
            'mge': {'civ2.exe': self.mge, 'Civ2Map.exe': self.editor, 'Tiles.dll': b'tiles-mge',
                    'Civ2Art.dll': b'art', 'RULES.TXT': b'@COSMIC\r\n', 'Game.txt': b'@GAME\r\n',
                    'Labels.txt': b'@LABELS\r\n', 'TERRAIN1.GIF': b'GIF89a', 'UNITS.GIF': b'GIF89b',
                    'ROME.SCN': b'scn', 'Readmev13.txt': b'Patch Version 1.3'},
        }[edition]
        files.update(swap)
        for rel, data in files.items():
            if data is not None:
                self.write(root, rel, data)
        return root

    def env(self, **extra):
        env = {'HOME': str(self.home)}
        env.update(extra)
        return env

    def run_cli(self, *argv):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            status = inv.main(list(argv))
        return status, out.getvalue()

    def test_tot_only_never_lends_its_root_to_mge(self):
        tot = self.make('CIVTOT', 'tot')
        report, status = inv.collect(['tot', 'mge'], [], self.env(CIVTOT_HOME=str(tot)), False)
        self.assertEqual(status, 1)
        self.assertEqual(report['editions']['tot'][0]['status'], 'ok')
        mge = report['editions']['mge'][0]
        self.assertEqual((mge['status'], mge['root']), ('missing', None))
        status, text = self.run_cli('--edition', 'mge')
        self.assertEqual(status, 1)
        self.assertIn('no root found', text)
        self.assertNotIn('CIVTOT', text.replace(str(tot), ''))

    def test_mge_only(self):
        mge = self.make('civ2mge', 'mge')
        report, status = inv.collect(['tot', 'mge'], [], self.env(CIVMGE_HOME=str(mge)), False)
        self.assertEqual(status, 1)
        self.assertEqual(report['editions']['mge'][0]['status'], 'ok')
        self.assertEqual(report['editions']['tot'][0]['status'], 'missing')

    def test_both_installed(self):
        tot, mge = self.make('CIVTOT', 'tot'), self.make('CIVMGE', 'mge')
        report, status = inv.collect(list(inv.EDITIONS), [], self.env(
            CIVTOT_HOME=str(tot), CIVMGE_HOME=str(mge)), True)
        self.assertEqual(status, 0, json.dumps(report, indent=1)[:600])
        self.assertTrue(report['ok'])
        for edition, root in (('tot', tot), ('mge', mge)):
            info = report['editions'][edition][0]
            self.assertEqual((info['status'], info['root'], info['edition_detected']), ('ok', str(root), edition))
            self.assertTrue(all(e['identity'] == 'recognized' for e in info['executables'].values()))

    def test_missing_installation_lists_hints_without_selecting_them(self):
        found = self.make('home/Games/civ2mge', 'mge')
        report, status = inv.collect(['mge'], [], self.env(), False)
        self.assertEqual(status, 1)
        entry = report['editions']['mge'][0]
        self.assertEqual(entry['status'], 'missing')
        self.assertEqual([h['root'] for h in entry['hints']], [str(found)])
        self.assertNotIn('edition', entry)

    def test_data_directory_and_sibling_resolution(self):
        self.make('data/CIVTOT', 'tot')
        self.make('data/CIVMGE', 'mge')
        report, status = inv.collect(list(inv.EDITIONS), [], self.env(TOTENGINE_DATA_DIR=str(self.tmp / 'data')), False)
        self.assertEqual(status, 0)
        self.assertEqual(report['editions']['tot'][0]['source'], 'TOTENGINE_DATA_DIR')
        self.assertEqual(report['editions']['mge'][0]['source'], 'TOTENGINE_DATA_DIR')
        shutil.rmtree(self.tmp / 'data' / 'CIVMGE')
        report, status = inv.collect(['mge'], [], self.env(CIVTOT_HOME=str(self.tmp / 'data' / 'CIVTOT')), False)
        self.assertEqual(status, 1)
        # The default location under HOME is used without any variable.
        self.make('home/totengine-data/CIVMGE', 'mge')
        report, status = inv.collect(['mge'], [], self.env(), False)
        self.assertEqual((status, report['editions']['mge'][0]['source']), (0, 'default data directory'))

    def test_incorrect_root_is_a_mismatch_not_a_substitution(self):
        tot = self.make('CIVTOT', 'tot')
        report, status = inv.collect(['mge'], [], self.env(CIVMGE_HOME=str(tot)), False)
        self.assertEqual(status, 1)
        info = report['editions']['mge'][0]
        self.assertEqual(info['status'], 'mismatch')
        self.assertEqual(info['edition_detected'], 'tot')
        self.assertIn('holds tot, not mge', info['notes'][0])
        self.assertNotIn('rules_sha256', info)
        report, status = inv.collect(['mge'], [str(tot)], self.env(), False)
        self.assertEqual(status, 1)
        self.assertEqual(report['editions']['mge'][0]['status'], 'mismatch')
        self.assertEqual(report['editions']['tot'], [])

    def test_duplicate_installation_is_reported_once_per_file(self):
        a = self.make('a', 'mge')
        b = self.make('b', 'mge')
        report, status = inv.collect(['mge'], [str(a), str(b)], self.env(), False)
        self.assertEqual(status, 0)
        self.assertEqual(len(report['duplicates']), 2)
        self.assertEqual(sorted(report['duplicates'][0]['roots']), [str(a), str(b)])
        _status, text = self.run_cli('--edition', 'mge', '--root', str(a), '--root', str(b))
        self.assertEqual(text.count('duplicate:'), 2)

    def test_mixed_installation(self):
        mixed = self.make('mixed', 'tot', **{'civ2.exe': self.mge})
        info = inv.inventory_root(mixed, 'tot')
        self.assertEqual((info['status'], info['edition_detected']), ('mismatch', 'mixed'))
        self.assertIn('civ2.exe (mge)', info['notes'][0])
        self.assertIn('civ2.bak (tot)', info['notes'][0])

    def test_patched_executable(self):
        root = self.make('CIVTOT', 'tot')
        info = inv.inventory_root(root, 'tot')
        self.assertEqual(info['status'], 'ok')
        exe = info['executables']['civ2.exe']
        self.assertEqual(exe['identity'], 'recognized')
        self.assertIn('entry point lies outside the code sections', exe['evidence'])
        patch = info['runtime_patch']
        self.assertTrue(patch['code_identical'] and patch['same_link_time'])
        self.assertEqual(patch['code_bytes_differing'], 0)
        self.assertEqual(patch['bytes_appended'], 16)
        self.assertLess(patch['bytes_differing_elsewhere'], 48)   # the section count, the entry point, one section header
        self.assertEqual(info['warnings'], [])

    def test_unknown_patched_executable_is_described_not_guessed(self):
        other = build_pe(version=TOT_VERSION, data=b'new build', imports=('KERNEL32.dll', 'TOTPP.dll'))
        other = append_loader(other)
        root = self.make('CIVTOT', 'tot', **{'civ2.exe': other})
        info = inv.inventory_root(root, 'tot')
        item = info['executables']['civ2.exe']
        self.assertEqual((item['identity'], item['edition']), ('unrecognized', 'tot'))
        self.assertTrue(any('not in the fingerprint table' in e for e in item['evidence']))
        self.assertTrue(any('TOTPP.dll' in e for e in item['evidence']))
        self.assertEqual(info['status'], 'ok')   # the same code under the unknown patcher
        self.assertEqual(info['warnings'], [])
        plain = self.make('plain', 'tot', **{'civ2.exe': self.bak})
        self.assertEqual(inv.inventory_root(plain, 'tot')['runtime_patch']['code_identical'], True)
        odd = self.make('odd', 'tot', **{'civ2.exe': build_pe(code=CODE[:-1] + b'\xc3', version=TOT_VERSION)})
        self.assertIn('differs from civ2.bak', ' '.join(inv.inventory_root(odd, 'tot')['warnings']))

    def test_unknown_executable_passes_unless_strict(self):
        unknown = build_pe(code=b'\x8b\x44\x24\x04\xc3' * 60, imports=('KERNEL32.dll',))
        root = self.make('CIVTOT', 'tot', **{'civ2.bak': unknown})
        info = inv.inventory_root(root, 'tot')
        self.assertEqual(info['executables']['civ2.bak']['identity'], 'unrecognized')
        self.assertIsNone(info['executables']['civ2.bak']['edition'])
        self.assertEqual(info['edition_detected'], 'tot')  # civ2.exe still says so
        report, status = inv.collect(['tot'], [], self.env(CIVTOT_HOME=str(root)), False)
        self.assertEqual(status, 0)
        report, status = inv.collect(['tot'], [], self.env(CIVTOT_HOME=str(root)), True)
        self.assertEqual(status, 1)
        self.assertIn('unrecognized executable under --strict', report['editions']['tot'][0]['warnings'])

    def test_executable_without_any_version_text_has_no_edition(self):
        bare = build_pe(imports=('KERNEL32.dll',))
        path = self.write(self.tmp / 'loose', 'civ2.exe', bare)
        got = inv.identify(path)
        self.assertEqual((got['identity'], got['edition']), ('unrecognized', None))
        self.assertIn('no version text', got['evidence'])

    def test_incomplete_resource_set(self):
        root = self.make('CIVTOT', 'tot')
        (root / 'Rules.txt').unlink()
        report, status = inv.collect(['tot'], [], self.env(CIVTOT_HOME=str(root)), False)
        self.assertEqual(status, 1)
        info = report['editions']['tot'][0]
        self.assertEqual(info['status'], 'incomplete')
        self.assertEqual(info['missing_required'], ['rules.txt'])
        installer = self.write(self.tmp / 'payload' / 'Civ2', 'civ2.exe', self.disc)
        info = inv.inventory_root(installer.parent, 'mge')
        self.assertEqual(info['status'], 'incomplete')
        self.assertIn('tiles.dll', info['missing_required'])

    def test_relocated_installation_has_the_same_identity(self):
        first = self.make('first', 'mge')
        second = self.tmp / 'somewhere else' / 'GAME'
        shutil.copytree(first, second)
        for path in second.rglob('*'):
            os.utime(path, (0, 0))
        self.write(second, 'Ph_Auto.SAV', b'save')
        self.write(second, 'XDaemon.log', b'log')
        self.write(second, 'CIV2.DAT', b'options')
        self.write(second, 'NOTES.txt', b'owner notes')
        a = inv.inventory_root(first, 'mge')
        b = inv.inventory_root(second, 'mge')
        self.assertEqual(a['rules_sha256'], b['rules_sha256'])
        self.assertEqual(a['executables']['civ2.exe']['sha256'], b['executables']['civ2.exe']['sha256'])
        self.assertEqual({k: v['sha256'] for k, v in a['data_files'].items()},
                         {k: v['sha256'] for k, v in b['data_files'].items()})
        self.assertEqual(b['runtime_written_files'], ['ph_auto.sav', 'xdaemon.log'])
        self.assertNotIn(str(first), a['rules_sha256'] + json.dumps(a['rule_sets']))
        self.write(second, 'RULES.TXT', b'@COSMIC\r\n; changed')
        self.assertNotEqual(a['rules_sha256'], inv.inventory_root(second, 'mge')['rules_sha256'])
        # An edit to a ToT game type's own rules moves the identity too.
        tot = self.make('CIVTOT', 'tot')
        before = inv.inventory_root(tot, 'tot')['rules_sha256']
        self.write(tot, 'Original/Rules.txt', b'@COSMIC\n2')
        self.assertNotEqual(before, inv.inventory_root(tot, 'tot')['rules_sha256'])

    def test_mge_reports_the_cleanroom_target_comparison(self):
        root = self.make('civ2mge', 'mge')
        target = inv.inventory_root(root, 'mge')['cleanroom_target']
        self.assertTrue(target['version_string_matches'] and target['patch_level_matches'])
        self.assertTrue(target['executable_sha256_matches'])
        other = self.make('disc', 'mge', **{'civ2.exe': self.disc})
        target = inv.inventory_root(other, 'mge')['cleanroom_target']
        self.assertFalse(target['version_string_matches'] or target['executable_sha256_matches'])

    def test_json_record_holds_no_machine_path(self):
        tot = self.make('CIVTOT', 'tot')
        out = self.tmp / 'record.json'
        status, text = self.run_cli('--edition', 'tot', '--json', '--out', str(out),
                                    *('--root', str(tot)))
        self.assertEqual(status, 0)
        report = json.loads(text)
        self.assertEqual(report['editions']['tot'][0]['root'], str(tot))
        record = json.loads(out.read_text())
        info = record['editions']['tot'][0]
        self.assertEqual(info['root'], 'CIVTOT')
        self.assertNotIn(str(self.tmp), out.read_text())
        self.assertNotIn('path', info['executables']['civ2.exe'])
        self.assertEqual(json.loads(out.read_text())['schema'], inv.SCHEMA)

    def test_fingerprint_prints_an_entry_for_a_new_build(self):
        path = self.write(self.tmp / 'new', 'civ2.exe', build_pe(version=b'5.4.1f Multiplayer 1-May-99'))
        _status, text = self.run_cli('--fingerprint', str(path))
        self.assertIn(inv._sha256(path.read_bytes()), text)
        self.assertIn("'5.4.1f Multiplayer 1-May-99'", text)
        known = self.write(self.tmp / 'new', 'civ2.bak', self.bak)
        _status, text = self.run_cli('--fingerprint', str(known))
        self.assertIn('already in KNOWN_BUILDS', text)

    def test_support_libraries_report_their_version_resource(self):
        dll = build_pe(code=b'\xc3' * 8, imports=(), is_dll=True, version_info={})
        root = self.make('CIVTOT', 'tot', **{'TOTPP.dll': dll})
        files = inv.inventory_root(root, 'tot')['data_files']
        self.assertEqual(files['totpp.dll']['version'], '1.2.3.4')
        self.assertEqual(files['tiles.dll'], {'size': len(b'tiles-tot'),
                                              'sha256': hashlib.sha256(b'tiles-tot').hexdigest()})

    def test_usage_error(self):
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as caught:
            inv.main(['--all', '--edition', 'tot'])
        self.assertEqual(caught.exception.code, 2)


if __name__ == '__main__':
    unittest.main()
