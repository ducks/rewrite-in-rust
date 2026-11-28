"""Synthetic legacy CLI: count exact labels and return sorted JSON pairs."""
import collections
import json
import sys
try:
    labels = json.load(sys.stdin)
    if not isinstance(labels, list) or any(not isinstance(x, str) for x in labels):
        raise ValueError()
    for label in labels:
        label.encode('utf-8')  # lone surrogate strings are invalid input
except (ValueError, UnicodeError):
    print('invalid input', file=sys.stderr)
    sys.exit(2)
counts = collections.Counter(labels)
print(json.dumps([[label, counts[label]] for label in sorted(counts)]))
