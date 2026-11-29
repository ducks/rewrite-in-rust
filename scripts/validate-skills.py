#!/usr/bin/env python3
"""Validate the bundle's restricted frontmatter and graph without dependencies."""
import json
from pathlib import Path
import re
import sys
root = Path(__file__).resolve().parents[1]
try:
    catalog = json.loads((root / 'skills.json').read_text())
    names = set()
    for node in catalog['skills']:
        name = node['name']
        assert re.fullmatch(r'[a-z0-9]+(?:-[a-z0-9]+)*', name) and len(name) < 64
        assert name not in names
        names.add(name)
        path = root / 'skills' / name / 'SKILL.md'
        text = path.read_text()
        # JSON strings are valid YAML scalars. Keep the local frontmatter subset
        # deliberate rather than interpreting arbitrary YAML with a homemade parser.
        front = re.match(r'---\nname: ([a-z0-9-]+)\ndescription: (".*")\n---\n', text)
        assert front and front[1] == name
        assert json.loads(front[2]) == node['description']
        assert len(node['description']) <= 1024
        assert '[TODO:' not in text
    assert names == {p.parent.name for p in (root / 'skills').glob('*/SKILL.md')}
    done = set()
    while done != names:
        ready = {n['name'] for n in catalog['skills'] if set(n['requires']) <= done}
        assert ready - done, 'Missing dependency or cycle'
        done |= ready
    for path in list((root / 'skills').rglob('*.md')) + list((root / 'guides').rglob('*.md')):
        for link in re.findall(r'\]\(([^)]+)\)', path.read_text()):
            if '://' in link or link.startswith('#'):
                continue
            target = (path.parent / link.split('#')[0]).resolve()
            assert target.is_relative_to(root) and target.is_file(), f'Broken reference: {path}: {link}'
    # Every executable guide must be registered with rustdoc, so new examples
    # cannot silently escape cargo test. Keep implementation in the Markdown.
    examples = (root / 'src/practice_examples.rs').read_text()
    for path in (root / 'guides/rust').glob('*.md'):
        fences = re.findall(r'^```([^\n]*)', path.read_text(), re.MULTILINE)
        if any(fence.startswith(('rust', 'compile_fail')) for fence in fences):
            expected = '../' + path.relative_to(root).as_posix()
            assert f'include_str!("{expected}")' in examples, f'Untested guide: {path}'
            assert not any('ignore' in fence or 'no_run' in fence for fence in fences), f'Unexecuted example: {path}'
    print(f'Validated {len(names)} skills, frontmatter, prerequisites, local references and example registration.')
except (AssertionError, KeyError, ValueError, OSError) as error:
    print(f'Skill validation failed: {error}', file=sys.stderr)
    sys.exit(1)
