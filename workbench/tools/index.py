#!/usr/bin/env python3
"""Write docs/INDEX.md: a line for each decision, plan step and labelled
row (`| T12 | ...`), with the file and line that hold it. It's for a
session to search instead of reading documents that have grown too long
to load. From curly, whose documents had passed a megabyte.

    python3 workbench/tools/index.py [ROOT]     write it (make index)

Once docs/INDEX.md exists, `make checks` fails when it's out of date. A
project with short documents doesn't need one.
"""

import glob
import os
import re
import sys

WHERE = os.path.join('docs', 'INDEX.md')
ENTRY = re.compile(r'^\*\*(D\d+(?: (?:to|and) D\d+)?)\. (.*)$')
LABEL = re.compile(r'^\| ([A-Z]\d+) \|(.*)$')


def clip(text, n=100):
    text = re.sub(r'\s+', ' ', text).replace('**', '').strip()
    return text if len(text) <= n else text[:n - 3].rstrip() + '...'


def lines(path):
    """(number, line), outside code blocks."""
    fence = False
    with open(path, encoding='utf-8') as f:
        for i, line in enumerate(f.read().split('\n'), 1):
            if line.lstrip().startswith('```'):
                fence = not fence
            elif not fence:
                yield i, line


def made(root):
    docs = [p for p in sorted(glob.glob(os.path.join(root, 'docs', '*.md'))) if os.path.basename(p) != 'INDEX.md']
    decisions, steps, labels, seen = [], [], [], set()
    for path in docs:
        name = os.path.basename(path)
        for i, line in lines(path):
            m = ENTRY.match(line) if name == 'DECISIONS.md' else None
            if m:
                decisions.append(f'- {m.group(1)} ({name}:{i}) {clip(m.group(2))}')
            if name.startswith('PLAN') and re.match(r'### \d', line):
                steps.append(f'- {name}:{i} {clip(line[4:])}')
            m = LABEL.match(line)
            if m and m.group(1) not in seen and m.group(1)[0] != 'D':
                seen.add(m.group(1))
                labels.append(f'- {m.group(1)} ({name}:{i}) {clip(m.group(2).strip(" |").replace("`", ""), 70)}')
    out = ['# Index', '', 'Written by `make index`; do not edit. Each line has the file and the line in it.', '']
    for title, found in (('Decisions', decisions), ('Plan steps', steps), ('Labelled rows', labels)):
        if found:
            out += [f'## {title}', '', *found, '']
    return '\n'.join(out)


def check(root='.'):
    """The failures, for checks.py. A project without an index has none."""
    path = os.path.join(root, WHERE)
    if not os.path.exists(path):
        return []
    with open(path, encoding='utf-8') as f:
        return [] if f.read() == made(root) else [f'{WHERE} is out of date; `make index`']


if __name__ == '__main__':
    root = sys.argv[1] if len(sys.argv) > 1 else '.'
    with open(os.path.join(root, WHERE), 'w', encoding='utf-8', newline='\n') as f:
        f.write(made(root))
