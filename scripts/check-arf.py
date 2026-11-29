#!/usr/bin/env python3
"""Verify generated migration plans using the actual ARF schema validator."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument("--arf", required=True, type=Path)
parser.add_argument("--rewrite", type=Path, default=Path("target/debug/rewrite-in-rust"))
args = parser.parse_args()
arf, rewrite = args.arf.resolve(), args.rewrite.resolve()
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    source = root / "source"
    source.mkdir()
    original = source / "app.py"
    original.write_text("print('hello')\n")
    output = root / "migration"
    subprocess.run([str(rewrite), "init", "--source", str(source), "--output",
                    str(output), "--from", "python"], check=True, capture_output=True)
    valid = subprocess.run([str(arf), "--project", str(output), "check", "--json"],
                           check=True, capture_output=True, text=True)
    assert json.loads(valid.stdout)["data"]["specs"] == 1
    draft = subprocess.run([str(arf), "--project", str(output), "check", "--ready"],
                           capture_output=True)
    assert draft.returncode != 0, "initializer must not claim a ready plan"
    assert original.read_text() == "print('hello')\n"
    assert list(source.iterdir()) == [original]
    assert not (output / ".arf" / ".git").exists()
print("ARF compatibility passed: draft plans validate, readiness is refused, source untouched")
