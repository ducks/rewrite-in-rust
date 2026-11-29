#!/usr/bin/env python3
"""Execute only this repository's synthetic fixture, never arbitrary user code."""
import json
import os
from pathlib import Path
import random
import subprocess
import sys
root = Path(__file__).resolve().parent
project = root.parents[1]
env = dict(os.environ)
env['CARGO_TARGET_DIR'] = str(project / 'target' / 'parity-example')
subprocess.run(['cargo', 'build', '--manifest-path', str(root/'rust/Cargo.toml'), '--locked', '--offline'], env=env, check=True)
binary = Path(env['CARGO_TARGET_DIR']) / 'debug' / 'rir-parity-example'
cases = [b'[]', b'["a","a","b"]', b'[" a","a",""]', b'{}', b'null', b'[true]', b'[1]', b'[null]', b'not json', b'["\\ud800"]', b'\xff']
rng = random.Random(1701)
alphabet = ['', ' ', 'A', 'a', 'zero', 'é', '🍋', 'line\nbreak', '\x00']
for _ in range(50):
    cases.append(json.dumps([rng.choice(alphabet) for _ in range(rng.randrange(20))]).encode())
for case in cases:
    old = subprocess.run([sys.executable, str(root/'source/labels.py')], input=case, capture_output=True, timeout=5)
    new = subprocess.run([str(binary)], input=case, capture_output=True, timeout=5)
    assert old.returncode == new.returncode, 'Exit mismatch'
    assert old.stderr == new.stderr, 'Error mismatch'
    if old.returncode == 0:
        assert old.stdout.endswith(b'\n') and new.stdout.endswith(b'\n')
        assert json.loads(old.stdout) == json.loads(new.stdout), 'Output/order mismatch'
    else:
        assert old.stdout == new.stdout == b''
print(f'{len(cases)} synthetic differential cases passed. No performance or production claim.')
