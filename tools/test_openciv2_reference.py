"""Synthetic-fixture tests for tools/openciv2_reference.py (#776). No real checkout is used."""
import contextlib
import hashlib
import io
import json
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import openciv2_reference as ref
from test_install_inventory import build_pe

GIT = ['git', '-c', 'user.name=t', '-c', 'user.email=t@example.invalid', '-c', 'commit.gpgsign=false']


class ReferenceTests(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(mock.patch.dict(os.environ, {'HOME': str(self.tmp / 'home'),
                                                        'TOTENGINE_DATA_DIR': str(self.tmp / 'data')}, clear=True))
        self.enterContext(mock.patch.object(ref, 'repo_root', lambda: str(self.tmp / 'projects' / 'totengine')))
        self.enterContext(mock.patch.object(ref, 'REFERENCES', json.loads(json.dumps(ref.REFERENCES))))
        self.env = {'HOME': str(self.tmp / 'home')}

    def checkout(self, name, url):
        path = self.tmp / name
        path.mkdir(parents=True)
        (path / ref.REFERENCES['fork']['marker']).parent.mkdir(parents=True)
        (path / ref.REFERENCES['fork']['marker']).write_text('x\n')
        subprocess.run(GIT + ['-C', str(path), 'init', '-q'], check=True)
        subprocess.run(GIT + ['-C', str(path), 'remote', 'add', 'origin', url], check=True)
        subprocess.run(GIT + ['-C', str(path), 'add', '-A'], check=True)
        subprocess.run(GIT + ['-C', str(path), 'commit', '-q', '-m', 'one'], check=True)
        return path

    def pin(self, path):
        return subprocess.run(['git', '-C', str(path), 'rev-parse', 'HEAD'], check=True,
                              capture_output=True, text=True).stdout.strip()

    def test_a_checkout_at_its_pin_with_the_expected_remote(self):
        path = self.checkout('openciv2', 'git@github.com:diegoami/openciv2.git')
        ref.REFERENCES['fork']['revision'] = self.pin(path)
        info = ref.describe(str(path), 'fork', self.env)
        self.assertEqual((info['status'], info['identity'], info['pin_matches']),
                         ('at the pinned revision', 'recognized', True))
        self.assertEqual((info['branch'], info['local_changes']), ('master', 0))
        self.assertEqual(info['remotes'], {'origin': 'https://github.com/diegoami/openciv2'})
        self.assertTrue(ref.report(dict(self.env, OPENCIV2_REFERENCE=str(path)), ['fork'])['ok'])

    def test_other_revisions_and_local_changes_are_reported_not_corrected(self):
        path = self.checkout('openciv2', 'https://github.com/diegoami/openciv2')
        first = self.pin(path)
        (path / 'second.txt').write_text('2')
        subprocess.run(GIT + ['-C', str(path), 'add', '-A'], check=True)
        subprocess.run(GIT + ['-C', str(path), 'commit', '-q', '-m', 'two'], check=True)
        ref.REFERENCES['fork']['revision'] = first
        info = ref.describe(str(path), 'fork', self.env)
        self.assertEqual(info['status'], 'newer than the pin (the pin is an ancestor)')
        self.assertTrue(info['pin_is_ancestor'] and not info['pin_matches'])
        self.assertFalse(ref.report(dict(self.env, OPENCIV2_REFERENCE=str(path)), ['fork'])['ok'])
        (path / 'second.txt').write_text('edited')
        self.assertEqual(ref.describe(str(path), 'fork', self.env)['local_changes'], 1)
        ref.REFERENCES['fork']['revision'] = '1' * 40
        info = ref.describe(str(path), 'fork', self.env)
        self.assertEqual(info['status'], 'does not contain the pin')
        head = subprocess.run(['git', '-C', str(path), 'rev-parse', 'HEAD'], capture_output=True, text=True).stdout
        self.assertEqual(info['revision'], head.strip())   # nothing was moved

    def test_an_unrelated_checkout_and_a_missing_one(self):
        other = self.checkout('other', 'https://github.com/someone/else')
        info = ref.describe(str(other), 'fork', self.env)
        self.assertEqual((info['status'], info['identity']), ('does not contain the pin', 'unrecognized'))
        plain = self.tmp / 'plain'
        plain.mkdir()
        self.assertEqual(ref.describe(str(plain), 'fork', self.env)['status'], 'not a git checkout')
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            status = ref.main(['--reference', 'cleanroom', '--json'])
        self.assertEqual(status, 1)
        report = json.loads(out.getvalue())
        self.assertEqual(report['references']['cleanroom']['status'], 'not found')
        self.assertEqual(report['references']['cleanroom']['expected']['revision'],
                         'b7b57c01760528cb86d5df0bd1068bd4d31333c6')

    def test_resolution_variable_then_beside_then_data_directory(self):
        path = self.checkout('anywhere', 'https://github.com/PeterJohnson/openciv2-cleanroom')
        (path / ref.REFERENCES['cleanroom']['marker']).parent.mkdir(parents=True, exist_ok=True)
        (path / ref.REFERENCES['cleanroom']['marker']).write_text('x')
        self.assertEqual(ref.locate('cleanroom', self.env), (None, None))
        found, source = ref.locate('cleanroom', dict(self.env, OPENCIV2_CLEANROOM_REFERENCE=str(path)))
        self.assertEqual((found, source), (str(path), 'OPENCIV2_CLEANROOM_REFERENCE'))
        beside = self.tmp / 'projects' / 'openciv2-cleanroom'
        shutil.copytree(path, beside)
        self.assertEqual(ref.locate('cleanroom', self.env), (str(beside), 'beside this repository'))
        shutil.rmtree(beside)
        data = self.tmp / 'data'
        shutil.copytree(path, data / 'references' / 'openciv2-cleanroom')
        self.assertEqual(ref.locate('cleanroom', dict(self.env, TOTENGINE_DATA_DIR=str(data)))[1], 'data directory')

    def test_ensure_makes_a_managed_copy_and_leaves_other_checkouts_alone(self):
        origin = self.checkout('origin', 'https://github.com/PeterJohnson/openciv2-cleanroom')
        (origin / ref.REFERENCES['cleanroom']['marker']).parent.mkdir(parents=True, exist_ok=True)
        (origin / ref.REFERENCES['cleanroom']['marker']).write_text('x\n')
        subprocess.run(GIT + ['-C', str(origin), 'add', '-A'], check=True)
        subprocess.run(GIT + ['-C', str(origin), 'commit', '-q', '--amend', '-m', 'one'], check=True)
        ref.REFERENCES['cleanroom'].update(url=str(origin), upstream=None, revision=self.pin(origin))
        # Someone's own checkout beside the repository, one commit past the pin: never touched.
        theirs = self.tmp / 'projects' / 'openciv2-cleanroom'
        shutil.copytree(origin, theirs)
        (theirs / 'later.txt').write_text('later')
        subprocess.run(GIT + ['-C', str(theirs), 'add', '-A'], check=True)
        subprocess.run(GIT + ['-C', str(theirs), 'commit', '-q', '-m', 'two'], check=True)
        env = dict(self.env, TOTENGINE_DATA_DIR=str(self.tmp / 'data'))
        managed = str(Path(env['TOTENGINE_DATA_DIR']) / 'references' / 'openciv2-cleanroom')
        path, notes = ref.ensure('cleanroom', env)
        self.assertEqual((path, notes[-1]), (managed, 'cloned a managed copy under the data directory'))
        self.assertTrue(any('left alone' in n and str(theirs) in n for n in notes))
        self.assertEqual(ref.describe(path, 'cleanroom', env)['status'], 'at the pinned revision')
        self.assertEqual(ref.describe(str(theirs), 'cleanroom', env)['status'], 'newer than the pin (the pin is an ancestor)')
        self.assertEqual((theirs / 'later.txt').read_text(), 'later')
        # A later run finds the managed copy at its pin; a moved pin moves it, unless it has local work.
        self.assertEqual(ref.ensure('cleanroom', env)[0], managed)
        shutil.rmtree(theirs)
        (origin / 'later.txt').write_text('later')
        subprocess.run(GIT + ['-C', str(origin), 'add', '-A'], check=True)
        subprocess.run(GIT + ['-C', str(origin), 'commit', '-q', '-m', 'two'], check=True)
        ref.REFERENCES['cleanroom']['revision'] = self.pin(origin)
        (Path(managed) / 'scratch.txt').write_text('wip')
        path, notes = ref.ensure('cleanroom', env)
        self.assertIsNone(path)
        self.assertEqual(notes[-1], 'the managed copy %s has local changes; it was left alone' % managed)
        self.assertEqual((Path(managed) / 'scratch.txt').read_text(), 'wip')
        (Path(managed) / 'scratch.txt').unlink()
        path, notes = ref.ensure('cleanroom', env)
        self.assertEqual((path, notes[-1]), (managed, 'moved the managed copy %s to the pin' % managed))
        self.assertEqual(ref.describe(path, 'cleanroom', env)['status'], 'at the pinned revision')

    def test_urls_are_compared_alike_and_lose_their_credentials(self):
        self.assertEqual(ref.normalize_url('https://user:secret@github.com/a/b.git?x=1#frag'), 'https://github.com/a/b')
        self.assertEqual(ref.normalize_url('ssh://git@github.com/a/b.git'), 'https://github.com/a/b')
        self.assertEqual(ref.normalize_url('https://github.com/a/b/'), 'https://github.com/a/b')
        self.assertNotIn('secret', ref.normalize_url('https://user:secret@github.com/a/b'))


class CitationTests(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.docs = self.tmp / 'cleanroom' / 'docs' / 'algorithms'
        self.docs.mkdir(parents=True)

    def cite(self, text):
        (self.docs / 'X01-x.md').write_text(text)

    def test_cited_files_and_addresses(self):
        self.cite('| civ2.exe | `%s`\n| Game.txt | `%s`\n'
                  % ('a' * 64, 'b' * 64)
                  + 'Read `Labels.txt`, SHA-256 `%s` (but `sub/Deep.txt` is `%s`).\n' % ('c' * 64, 'd' * 64)
                  + 'At 0x4be995 and 005b8a81, not 0x1234 or 0x12345 or 0x1234567.\n')
        files, addresses = ref.cited_identities(str(self.tmp / 'cleanroom'))
        self.assertEqual({k: sorted(v) for k, v in files.items()},
                         {'civ2.exe': ['a' * 64], 'Game.txt': ['b' * 64], 'Labels.txt': ['c' * 64]})
        self.assertEqual(addresses, {0x4be995, 0x5b8a81, 0x1234567})

    @unittest.skipUnless(shutil.which('objdump'), 'objdump is not installed')
    def test_check_mge_against_citations(self):
        root = self.tmp / 'mge'
        root.mkdir()
        exe = build_pe(code=b'\xb8\x01\x00\x00\x00' + b'\x90' * 9, imports=('KERNEL32.dll',))
        (root / 'civ2.exe').write_bytes(exe)
        (root / 'Game.txt').write_bytes(b'rules\n')
        (root / 'cv.dll').write_bytes(b'dll\n')
        base = 0x400000 + 0x200
        self.cite('| civ2.exe | `%s`\n| GAME.TXT | `%s`\n| cv.dll | `%s`\n'
                  % ('f' * 64, hashlib.sha256(b'rules\n').hexdigest(), hashlib.sha256(b'other').hexdigest())
                  + 'Code at 0x%x begins an instruction; 0x%x does not; 0x%x is outside the code.\n'
                  % (base + 5, base + 1, base + 40))
        result = ref.check_mge(str(root), str(self.tmp / 'cleanroom'), control_exe=str(root / 'civ2.exe'))
        rows = {r['file']: r for r in result['files']}
        self.assertEqual((rows['civ2.exe']['identical'], rows['GAME.TXT']['identical'], rows['cv.dll']['identical']),
                         (False, True, False))
        self.assertEqual(rows['GAME.TXT']['local_name'], 'Game.txt')   # found without regard to case
        a = result['addresses']
        self.assertEqual((a['inside_code'], a['on_instruction_boundary']), (2, 1))
        self.assertEqual(a['off_boundary'], ['0x%x' % (base + 1)])
        self.assertEqual(result['control']['on_instruction_boundary'], 1)
        self.assertNotIn(str(self.tmp), json.dumps(result))


if __name__ == '__main__':
    unittest.main()
