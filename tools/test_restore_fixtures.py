"""Synthetic-fixture tests for tools/restore_fixtures.py (#791). No Drive and no original file is used."""
import hashlib
import json
import os
import shutil
import stat
import subprocess
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

import restore_fixtures as rf

SECRET = '[totengine-drive]\ntype = drive\ntoken = SECRET-TOKEN-VALUE\n'


class Artifact:
    """A tiny two-member archive split into two parts, as the manifest describes one."""

    def __init__(self, folder, extra_member=False):
        self.folder = folder
        src = folder / 'src'
        for rel, data in {'GAME/civ2.exe': b'MZ-game', 'GAME/Rules.txt': b'@COSMIC\n', 'GAME/scn/a.scn': b's',
                          'GAME/XDaemon.log': b'log', 'DISC/civ2.exe': b'MZ-disc'}.items():
            path = src / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        if extra_member:
            (src / 'EXTRA').mkdir()
            (src / 'EXTRA' / 'x.txt').write_bytes(b'x')
        members = [('GAME', src / 'GAME'), ('DISC', src / 'DISC')] + (
            [('EXTRA', src / 'EXTRA')] if extra_member else [])
        archive = folder / 'x.tar.gz'
        info = rf.pack(members, str(archive))
        data = archive.read_bytes()
        self.parts = folder / 'parts'
        self.parts.mkdir()
        self.data = data
        cut = len(data) // 2
        art = dict(editions=['mge'], path='fixtures/x/<identity>', archive='x.tar.gz', bytes=len(data),
                   sha256=info['sha256'], members=[m for m, _ in members],
                   required=['GAME/civ2.exe', 'GAME/Rules.txt'], parts=[])
        for i, blob in enumerate((data[:cut], data[cut:])):
            name = 'x.tar.gz.part%02d' % i
            (self.parts / name).write_bytes(blob)
            art['parts'].append(dict(name=name, size=len(blob), sha256=hashlib.sha256(blob).hexdigest()))
        self.art = art

    def write_part(self, index, blob):
        (self.parts / self.art['parts'][index]['name']).write_bytes(blob)


class RestoreTests(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(mock.patch.dict(os.environ, {}, clear=True))
        self.thing = Artifact(self.tmp)
        self.root = self.tmp / 'data'
        self.manifest = {'remote': 'totengine-drive', 'root': 'ToTEngine-fixtures', 'artifacts': {'x': self.thing.art}}
        self.lines = []

    def restore(self, **kw):
        art = dict(self.thing.art, **kw.pop('artifact', {}))
        kw.setdefault('parts_dir', str(self.thing.parts))
        return rf.restore(art, 'x', kw.pop('data_root', str(self.root)), self.manifest,
                          log=self.lines.append, **kw)

    def test_a_good_restore_and_its_repeat(self):
        self.assertEqual(self.restore(), 'restored')
        self.assertEqual((self.root / 'GAME' / 'civ2.exe').read_bytes(), b'MZ-game')
        self.assertEqual((self.root / 'DISC' / 'civ2.exe').read_bytes(), b'MZ-disc')
        self.assertFalse((self.root / 'GAME' / 'XDaemon.log').exists())
        mode = stat.S_IMODE(os.stat(self.root / 'GAME' / 'civ2.exe').st_mode)
        self.assertEqual(mode, 0o600)   # the owner's copy of the game stays private
        receipt = json.loads((self.root / rf.RECEIPT).read_text())
        self.assertEqual(receipt['x']['sha256'], self.thing.art['sha256'])
        self.assertEqual(sorted(p.name for p in self.root.iterdir() if p.name.startswith('.restore')), [])
        self.assertEqual(self.restore(), 'present')
        self.assertEqual(rf.verify(self.thing.art, 'x', str(self.root)), [])
        # A complete tree without a receipt is kept, not downloaded again.
        (self.root / rf.RECEIPT).unlink()
        self.assertEqual(self.restore(), 'present')
        self.assertIn('found complete', self.lines[-1])

    def test_a_corrupt_part_is_named_and_nothing_lands(self):
        self.thing.write_part(1, b'\x00' + self.thing.data[len(self.thing.data) // 2 + 1:])
        with self.assertRaises(rf.RestoreError) as caught:
            self.restore()
        self.assertIn('x.tar.gz.part01', str(caught.exception))
        self.assertIn('SHA-256', str(caught.exception))
        self.assertEqual([p.name for p in self.root.iterdir()], ['.downloads'])   # no staging left
        self.assertEqual(os.listdir(self.root / '.downloads' / 'x'), ['x.tar.gz.part00'])   # only the good part is kept
        self.assertFalse((self.root / 'GAME').exists())

    def test_a_truncated_part_without_a_recorded_hash(self):
        art = self.thing.art
        art['parts'][1]['sha256'] = None
        self.thing.write_part(1, self.thing.data[len(self.thing.data) // 2:][:-5])
        with self.assertRaises(rf.RestoreError) as caught:
            self.restore()
        self.assertIn('part01', str(caught.exception))
        self.assertFalse((self.root / 'GAME').exists())

    def test_a_wrong_archive_digest_and_an_unexpected_member(self):
        art = dict(self.thing.art, sha256='0' * 64)
        art['parts'] = [dict(p, sha256=None) for p in self.thing.art['parts']]
        with self.assertRaises(rf.RestoreError) as caught:
            self.restore(artifact=art)
        self.assertIn('joined archive', str(caught.exception))
        self.assertFalse((self.root / 'GAME').exists())
        other = Artifact(self.tmp / 'extra', extra_member=True)
        other.art['members'] = ['GAME', 'DISC']   # the manifest does not admit the extra directory
        self.manifest['artifacts']['x'] = other.art
        self.thing = other
        with self.assertRaises(rf.RestoreError) as caught:
            self.restore()
        self.assertIn("unexpected archive member 'EXTRA/x.txt'", str(caught.exception))
        self.assertFalse((self.root / 'GAME').exists())
        self.thing = Artifact(self.tmp / 'plain')
        self.manifest['artifacts']['x'] = self.thing.art
        with self.assertRaises(rf.RestoreError) as caught:
            self.restore(artifact=dict(self.thing.art, required=['GAME/nope.txt']))
        self.assertIn('lacks GAME/nope.txt', str(caught.exception))

    def test_an_earlier_tree_is_kept_aside_never_deleted(self):
        old = self.root / 'GAME'
        old.mkdir(parents=True)
        (old / 'old.txt').write_bytes(b'owner work')
        self.assertEqual(self.restore(), 'restored')   # incomplete trees are replaced, never merged
        self.assertEqual(sorted(p.name for p in old.parent.iterdir() if p.name == 'GAME'), ['GAME'])
        self.assertEqual((self.root / 'GAME' / 'old.txt').exists(), False)
        self.assertEqual(self.restore(), 'present')
        kept = [p for p in self.root.iterdir() if p.name.startswith('.replaced-GAME-')]
        self.assertEqual(len(kept), 1)
        self.assertEqual((kept[0] / 'old.txt').read_bytes(), b'owner work')
        self.assertEqual((self.root / 'GAME' / 'civ2.exe').read_bytes(), b'MZ-game')

    def test_a_missing_part_and_a_failing_rclone(self):
        (self.thing.parts / 'x.tar.gz.part01').unlink()
        with self.assertRaises(rf.RestoreError) as caught:
            self.restore()
        self.assertIn('not in', str(caught.exception))
        calls = []

        def fake_rclone(command, **_kw):
            calls.append(command)
            self.assertTrue(command[-1].endswith('.partial') and os.path.isdir(os.path.dirname(command[-1])))
            self.assertTrue(os.path.isfile(command[command.index('--config') + 1]))
            return SimpleNamespace(returncode=7, stderr='boom')
        with mock.patch.object(rf.shutil, 'which', lambda name: '/usr/bin/rclone'), \
                mock.patch.object(rf.subprocess, 'run', side_effect=fake_rclone), \
                mock.patch.dict(os.environ, {'TOTENGINE_RCLONE_CONFIG': SECRET}):
            with self.assertRaises(rf.RestoreError) as caught:
                self.restore(parts_dir=None)
        self.assertIn('rclone could not fetch x.tar.gz.part01 (exit 7: fatal error)', str(caught.exception))
        self.assertNotIn('SECRET-TOKEN', str(caught.exception))
        self.assertEqual(rf.remote_path(self.manifest, self.thing.art, self.thing.art['parts'][0]),
                         'totengine-drive:ToTEngine-fixtures/fixtures/x/<identity>/x.tar.gz.part00')
        self.assertEqual(rf.last_error('2026/12/24 18:50:12 NOTICE: fixtures/x/y: Directory not found '
                                       '(token ya29.AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA)'),
                         '; fixtures/x/y: Directory not found (token <blanked>)')
        self.assertEqual(rf.last_error('nothing here'), '')
        self.assertFalse((self.root / 'GAME').exists())

    def test_the_secret_configuration_lives_only_in_the_staging_directory(self):
        stage = self.tmp / 'stage'
        stage.mkdir()
        with mock.patch.dict(os.environ, {'TOTENGINE_RCLONE_CONFIG': SECRET}):
            args = rf.rclone_config(str(stage))
        self.assertEqual(args, ['--config', str(stage / 'rclone.conf')])
        self.assertEqual(stat.S_IMODE(os.stat(stage / 'rclone.conf').st_mode), 0o600)
        with mock.patch.dict(os.environ, {}, clear=True):
            self.assertEqual(rf.rclone_config(str(stage)), [])


@unittest.skipUnless(shutil.which('rclone'), 'rclone is not installed')
class RcloneTests(unittest.TestCase):
    """The download path with a real rclone: a local remote standing in for the Drive."""

    def test_two_parts_through_rclone_with_a_secret_configuration(self):
        tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(mock.patch.dict(rf._WRITTEN, {}, clear=True))
        thing = Artifact(tmp)
        remote = tmp / 'remote' / thing.art['path']
        remote.mkdir(parents=True)
        for part in thing.art['parts']:
            shutil.copy2(thing.parts / part['name'], remote / part['name'])
        secret = '[fixtures]\ntype = alias\nremote = %s\n' % (tmp / 'remote')
        environment = {'TOTENGINE_RCLONE_CONFIG': secret, 'PATH': os.environ['PATH']}   # rclone may be in ~/.local/bin
        manifest = tmp / 'manifest.json'
        manifest.write_text(json.dumps({'schema': rf.SCHEMA, 'remote': 'fixtures', 'root': '.',
                                        'artifacts': {'x': thing.art}}))
        root = tmp / 'data'
        command = ['restore', '--manifest', str(manifest), '--editions', 'mge', '--data-root', str(root)]
        with mock.patch.dict(os.environ, environment, clear=True):
            status = rf.main(command)
        self.assertEqual(status, 0)
        self.assertEqual((root / 'GAME' / 'civ2.exe').read_bytes(), b'MZ-game')
        self.assertEqual(sorted(os.listdir(root)), ['.downloads', '.totengine-restore.json', 'DISC', 'GAME'])
        self.assertNotIn(secret, json.loads((root / '.totengine-restore.json').read_text()).__str__())
        with mock.patch.dict(os.environ, environment, clear=True):
            self.assertEqual(rf.main(command), 0)
            self.assertEqual(rf.main(command[:1] + ['--manifest', str(manifest), '--editions', 'other']
                                     + command[command.index('--data-root'):]), 2)
        self.assertEqual(sorted(os.listdir(root / '.downloads' / 'x')), ['x.tar.gz.part00', 'x.tar.gz.part01'])


class FileArtifactTests(unittest.TestCase):
    def test_a_file_that_is_not_an_archive(self):
        tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(mock.patch.dict(os.environ, {}, clear=True))
        blob = bytes(range(256)) * 3000
        (tmp / 'p').mkdir()
        (tmp / 'p' / 'image.zip.part00').write_bytes(blob[:400000])
        (tmp / 'p' / 'image.zip.part01').write_bytes(blob[400000:])
        art = dict(editions=['disc'], path='fixtures/disc/<id>', archive='image.zip', format='file', bytes=len(blob),
                   sha256=hashlib.sha256(blob).hexdigest(), members=['disc/image.zip'],
                   required=['disc/image.zip'], parts=[])
        for i, n in enumerate((400000, len(blob) - 400000)):
            art['parts'].append(dict(name='image.zip.part%02d' % i, size=n))
        root = tmp / 'data'
        self.assertEqual(rf.restore(art, 'd', str(root), {'remote': 'x'}, parts_dir=str(tmp / 'p'), log=lambda *_: None),
                         'restored')
        self.assertEqual((root / 'disc' / 'image.zip').read_bytes(), blob)
        self.assertEqual(stat.S_IMODE(os.stat(root / 'disc' / 'image.zip').st_mode), 0o600)
        bad = dict(art, sha256='0' * 64)
        with self.assertRaises(rf.RestoreError) as caught:
            rf.restore(bad, 'd2', str(root), {'remote': 'x'}, parts_dir=str(tmp / 'p'), log=lambda *_: None)
        self.assertIn('the joined file does not match', str(caught.exception))
        self.assertEqual([n for n in os.listdir(root) if n.startswith('.restore')], [])

    def test_packing_keeps_the_links_a_toolchain_needs_and_refuses_the_others(self):
        folder = self.enterContext(tempfile.TemporaryDirectory())
        tree = Path(folder) / 'wasi'
        (tree / 'bin').mkdir(parents=True)
        (tree / 'bin' / 'llvm-nm').write_bytes(b'\x7fELF')
        (tree / 'bin' / 'nm').symlink_to('llvm-nm')
        (tree / 'lib').mkdir()
        (tree / 'lib' / 'libL.so.19').write_bytes(b'lib')
        (tree / 'lib' / 'libL.so').symlink_to('../lib/libL.so.19')
        info = rf.pack([('openciv2-toolchain', str(tree))], folder + '/t.tar.gz')
        names = subprocess.run(['tar', '-tvzf', folder + '/t.tar.gz'], capture_output=True, text=True).stdout
        self.assertIn('openciv2-toolchain/bin/nm -> llvm-nm', names)
        self.assertIn('openciv2-toolchain/lib/libL.so -> ../lib/libL.so.19', names)
        self.assertEqual(info['sha256'], rf.sha256_file(folder + '/t.tar.gz'))
        (tree / 'bin' / 'escapes').symlink_to('../../../etc/passwd')
        with self.assertRaises(rf.RestoreError) as caught:
            rf.pack([('openciv2-toolchain', str(tree))], folder + '/u.tar.gz')
        self.assertIn('leaves', str(caught.exception))


class ManifestTests(unittest.TestCase):
    def test_selection_and_validation(self):
        good = {'schema': rf.SCHEMA, 'remote': 'totengine-drive', 'artifacts': {
            'a': dict(editions=['tot'], path='p', archive='a', parts=[dict(name='a0', size=5)], sha256='1' * 64,
                      members=['CIVTOT'], required=['CIVTOT/civ2.bak']),
            'b': dict(editions=['mge'], path='q', archive='b', parts=[dict(name='b0', size=1)], sha256='2' * 64,
                      members=['CIVMGE'], required=[])}}
        path = self.enterContext(tempfile.TemporaryDirectory()) + '/m.json'
        Path(path).write_text(json.dumps(good))
        manifest = rf.load_manifest(path)
        self.assertEqual(rf.select(manifest, ['tot', 'mge']), ['a', 'b'])
        self.assertEqual(rf.select(manifest, ['mge']), ['b'])
        with self.assertRaises(rf.RestoreError):
            rf.select(manifest, ['mge', 'other'])
        Path(path).write_text(json.dumps(dict(good, schema='other')))
        with self.assertRaises(rf.RestoreError):
            rf.load_manifest(path)
        bad = json.loads(json.dumps(good))
        bad['artifacts']['a']['bytes'] = 6
        Path(path).write_text(json.dumps(bad))
        with self.assertRaises(rf.RestoreError) as caught:
            rf.load_manifest(path)
        self.assertIn('do not add up', str(caught.exception))
        self.assertTrue(os.path.isfile(rf.DEFAULT_MANIFEST))
        committed = rf.load_manifest(rf.DEFAULT_MANIFEST)['artifacts']
        self.assertEqual(sorted(committed), ['civmge', 'dotnet-sdk', 'mge-disc-image', 'openciv2-build',
                                            'openciv2-toolchain', 'patches', 'tot-puma'])
        self.assertEqual(committed['mge-disc-image']['format'], 'file')
        for name, art in committed.items():
            self.assertEqual(sum(part['size'] for part in art['parts']), art['bytes'], name)
            self.assertTrue(all(len(part['sha256']) == 64 for part in art['parts']), name)

    def test_packing_is_deterministic_and_skips_runtime_state(self):
        folder = self.enterContext(tempfile.TemporaryDirectory())
        game = Path(folder) / 'GAME'
        (game / 'SCENARIO' / 'X').mkdir(parents=True)
        (game / 'SCENARIO' / 'X' / 'RULES.TXT').write_bytes(b'rules')
        (game / 'Saved Games').mkdir()
        (game / 'Videos').mkdir()
        (game / 'Videos' / 'Opening.avi').write_bytes(b'video')
        (game / 'civ.ini').write_bytes(b'options')
        (game / 'TUTORIAL.SAV').write_bytes(b'shipped')
        (game / 'Ph_Auto.SAV').write_bytes(b'owner game')
        (game / 'civ2.exe').write_bytes(b'MZ')
        os.symlink('civ2.exe', game / 'link.exe')
        first = rf.pack([('GAME', str(game))], folder + '/1.tar.gz')
        os.utime(game / 'civ2.exe', (0, 0))
        (game / 'civ2.exe').write_bytes(b'MZ')
        second = rf.pack([('GAME', str(game))], folder + '/2.tar.gz')
        self.assertEqual(first['sha256'], second['sha256'])   # the same files, the same bytes
        self.assertEqual(first['sha256'], hashlib.sha256(Path(folder, '1.tar.gz').read_bytes()).hexdigest())
        names = subprocess.run(['tar', '-tzf', folder + '/1.tar.gz'], capture_output=True, text=True).stdout.split()
        self.assertEqual(sorted(names), ['GAME/SCENARIO/X/RULES.TXT', 'GAME/TUTORIAL.SAV',
                                         'GAME/Videos/Opening.avi', 'GAME/civ2.exe', 'GAME/link.exe'])


if __name__ == '__main__':
    unittest.main()
