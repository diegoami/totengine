"""Integration check with authored rules. Pass the built totctl path."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

with tempfile.TemporaryDirectory() as root:
    runner = Path(__file__).with_name('agent_batch.py')
    out = Path(root)
    cmd = [sys.executable, runner, out, '--exe', sys.argv[1], '--seeds', '7',
           '--width', '32', '--height', '16', '--civs', '2', '--rounds', '10', '--walkthrough']
    subprocess.run(cmd + ['--policies', 'hold', 'advance', '--workers', '2'], check=True)
    records = sorted(out.glob('*/game.totrec'))
    assert len(records) == 2
    first = records[0].stat().st_mtime_ns
    records[1].parent.rename(out / '.partial-interrupted')
    subprocess.run(cmd, check=True)
    assert records[0].stat().st_mtime_ns == first
    assert records[1].read_bytes() == (out / '.partial-interrupted/game.totrec').read_bytes()
    page = records[1].with_name('index.html').read_text(encoding='utf-8')
    assert page == (out / '.partial-interrupted/index.html').read_text(encoding='utf-8')
    data = json.JSONDecoder().raw_decode(page.split('const run=', 1)[1])[0]
    assert data['outcome'] == 'round-limit' and len(data['frames']) == 11
    assert all(len(frame['tiles']) < 256 for frame in data['frames'])
    assert all('revision' not in frame for frame in data['frames'])
    rows = json.loads((out / 'results.json').read_text())['attempts']
    assert len(rows) == 2 and all(r['verified'] and r['rounds'] == 10 and not r['win'] for r in rows)
    records[0].write_bytes(b'changed')
    result = subprocess.run(cmd, capture_output=True)
    assert result.returncode and b'recording changed' in result.stderr
