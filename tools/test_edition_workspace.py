"""Synthetic-fixture tests for tools/edition_workspace.py (#790). No original file is used."""
import hashlib
import os
import subprocess
import tempfile
import time
import unittest
from pathlib import Path
import edition_workspace as ew
from test_install_inventory import MGE_VERSION, TOT_VERSION, build_pe


class WorkspaceTests(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.data = self.tmp / 'data'
        self.mge = self.make_install('civ2mge', 'civ2.exe', MGE_VERSION, 'RULES.TXT', 'TERRAIN1.GIF')
        self.tot = self.make_install('CIVTOT', 'civ2.exe', TOT_VERSION, 'Rules.txt', 'Terrain1.gif')
        self.env = {'HOME': str(self.tmp / 'home'), 'TOTENGINE_DATA_DIR': str(self.data),
                    'CIVMGE_HOME': str(self.mge), 'CIVTOT_HOME': str(self.tot)}

    def make_install(self, name, exe, version, rules, terrain):
        root = self.tmp / name
        root.mkdir()
        (root / exe).write_bytes(build_pe(version=version))
        for file in (rules, 'Game.txt', 'Labels.txt', 'Tiles.dll', 'Civ2Art.dll', terrain, 'UNITS.GIF'):
            (root / file).write_bytes(b'file:' + file.encode())
        (root / 'CIV2.DAT').write_bytes(b'options')
        (root / 'Ph_Auto.SAV').write_bytes(b'owner game')
        (root / 'XDaemon.log').write_bytes(b'log')
        (root / 'Video').mkdir()
        (root / 'Video' / 'Opening.avi').write_bytes(b'video')
        (root / 'SCENARIO' / 'X').mkdir(parents=True)
        (root / 'SCENARIO' / 'X' / 'RULES.TXT').write_bytes(b'scenario rules')
        return root

    def hashes(self, root):
        return {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest()
                for p in sorted(root.rglob('*')) if p.is_file()}

    def test_layout_variables_and_repeat(self):
        quiet = []
        run = Path(ew.create('mge', self.env, 'smoke', log=quiet.append))
        self.assertEqual(str(run), str(self.data / 'work' / 'mge' / 'runs' / 'smoke'))
        for folder in ew.LAYOUT:
            self.assertTrue((self.data / 'work' / 'mge' / folder).is_dir(), folder)
        for folder in ew.RUN_LAYOUT:
            self.assertTrue((run / folder).is_dir(), folder)
        self.assertEqual(ew.create('mge', self.env, 'smoke', log=quiet.append), str(run))
        self.assertIn('already there', quiet[-1])
        values = dict(ew.variables('mge', self.env, 'smoke'))
        self.assertEqual(values['WINEPREFIX'], str(self.data / 'work' / 'mge' / 'wine'))
        self.assertEqual((values['CIVMGE_HOME'], values['TOT_EDITION'], values['TOT_RUN']),
                         (str(self.mge), 'mge', str(run)))
        self.assertNotIn('CIVTOT_HOME', values)      # one edition per run
        with self.assertRaises(ew.WorkspaceError):
            ew.create('mge', self.env, 'not a name!')

    def test_guard_refuses_installations_links_and_hard_links(self):
        work = Path(ew.create('tot', self.env, 'scratch'))
        with self.assertRaises(ew.WorkspaceError) as caught:
            ew.guard(str(self.tot), self.env)
        self.assertIn('read-only', str(caught.exception))
        with self.assertRaises(ew.WorkspaceError):    # a directory that holds an installation
            ew.guard(str(self.tmp), self.env)
        target = work / 'home' / 'link'
        target.symlink_to(self.tot / 'civ2.exe')
        with self.assertRaises(ew.WorkspaceError) as caught:
            ew.guard(work, self.env)
        self.assertIn('links into the installation', str(caught.exception))
        target.unlink()
        os.link(self.tot / 'civ2.exe', target)
        with self.assertRaises(ew.WorkspaceError) as caught:
            ew.guard(work, self.env)
        self.assertIn('never hard links', str(caught.exception))
        target.unlink()
        (target).write_bytes(b'mine')
        (work / 'home' / 'elsewhere').symlink_to(self.tmp / 'nowhere')   # a dangling link of one's own
        self.assertEqual(len(ew.guard(work, self.env)), 1)

    def test_a_work_directory_inside_an_installation_is_refused_before_writing(self):
        env = dict(self.env, TOTENGINE_WORK_DIR=str(self.mge / 'work'))
        with self.assertRaises(ew.WorkspaceError) as caught:
            ew.create('mge', env, 'x')
        self.assertIn('inside the installation', str(caught.exception))
        self.assertFalse((self.mge / 'work').exists())
        self.assertEqual(ew.work_root(env), str(self.mge / 'work'))
        self.assertEqual(ew.work_root({'HOME': str(self.tmp / 'home')}),
                         str(self.tmp / 'home' / 'totengine-data' / 'work'))

    def test_copy_runtime_makes_real_copies_of_the_asked_edition_only(self):
        before = self.hashes(self.mge)
        game = Path(ew.copy_runtime('mge', self.env, 'smoke', log=lambda *_: None))
        self.assertEqual(game, self.data / 'work' / 'mge' / 'runs' / 'smoke' / 'game')
        for name in ('civ2.exe', 'RULES.TXT', 'SCENARIO/X/RULES.TXT'):
            self.assertEqual(hashlib.sha256((Path(game) / name).read_bytes()).hexdigest(),
                             hashlib.sha256((self.mge / name).read_bytes()).hexdigest())
            self.assertNotEqual(os.stat(Path(game) / name).st_ino, os.stat(self.mge / name).st_ino)
        for name in ('CIV2.DAT', 'Ph_Auto.SAV', 'XDaemon.log', 'Video'):
            self.assertFalse((Path(game) / name).exists(), name)
        self.assertEqual(before, self.hashes(self.mge))
        record = (game.parent / 'working-copy.json').read_text()
        self.assertIn('"edition": "mge"', record)
        with self.assertRaises(ew.WorkspaceError) as caught:     # an explicit ToT root is not an MGE one
            ew.copy_runtime('mge', dict(self.env, CIVMGE_HOME=str(self.tot)), 'smoke2', log=lambda *_: None)
        self.assertIn('not a usable mge installation: mismatch', str(caught.exception))
        with self.assertRaises(ew.WorkspaceError) as caught:
            ew.copy_runtime('mge', {k: v for k, v in self.env.items() if k != 'CIVMGE_HOME'}, 'smoke3',
                            log=lambda *_: None)
        self.assertIn('CIVMGE_HOME is not set', str(caught.exception))
        self.assertFalse((self.data / 'work' / 'mge' / 'runs' / 'smoke2').exists())

    def test_a_workspace_whose_prefix_a_process_uses_is_left_alone(self):
        ew.create('mge', self.env)
        prefix = self.data / 'work' / 'mge' / 'wine'
        self.assertEqual(ew.in_use(str(prefix)), [])
        sleeper = subprocess.Popen(['sleep', '4'], env={'WINEPREFIX': str(prefix), 'PATH': os.environ['PATH']})
        try:
            for _ in range(50):
                if ew.in_use(str(prefix)):
                    break
                time.sleep(0.02)
            self.assertEqual(ew.in_use(str(prefix)), [sleeper.pid])
            with self.assertRaises(ew.WorkspaceError) as caught:
                ew.create('mge', self.env, 'later')
            self.assertIn('in use by process %d' % sleeper.pid, str(caught.exception))
            self.assertFalse((self.data / 'work' / 'mge' / 'runs' / 'later').exists())
        finally:
            sleeper.wait()
        self.assertEqual(ew.in_use(str(prefix)), [])


if __name__ == '__main__':
    unittest.main()
