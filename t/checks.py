#!/usr/bin/env python3
"""This language's checks: the shared ones (workbench/tools/checks.py,
whose first lines say what each does), and its own:

  oracle    Every program in t/, examples/ and wanted/ prints under the
            first rs-slight (t/oracle.sh) what its .expected says (D2).
            `--write` writes each .expected from it instead (make oracle).
            A program that's meant to differ says so in its first lines,
            `; differs: D12`, and its .expected is by hand.
"""

import glob
import os
import re
import subprocess
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(ROOT, 'workbench', 'tools'))
import checks

OLD = os.path.abspath(os.path.join(ROOT, 'build', 'oracle', 'slight'))


def says(path):
    """What the first rs-slight prints of a program, as t/run.sh has it,
    without the stack trace of an uncaught error or a dead process (D5)."""
    folder, name = os.path.split(path)
    stem = path[:-len('.slight')]
    stdin = stem + '.stdin'
    args = []
    if os.path.exists(stem + '.args'):
        with open(stem + '.args', encoding='utf-8') as f:
            args = f.read().split()
    else:
        with open(path, encoding='utf-8') as f:
            args = [a for line in re.findall(r'^; args: (.*)$', f.read(), re.M) for a in line.split()]
    with open(stdin if os.path.exists(stdin) else os.devnull, 'rb') as given:
        r = subprocess.run([OLD, name] + args, cwd=folder, stdin=given, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=60)
    out = re.sub(rb'((?:: unhandled|^process \d+ died): [^\n]*\n)(    [^\n]*\n)+', rb'\1', r.stdout, flags=re.M)
    return out + (f'exit: {r.returncode}\n'.encode() if r.returncode else b'')


def check_oracle():
    if not os.path.exists(OLD):
        return ['oracle: no build/oracle/slight; run t/oracle.sh']
    bad, n = [], 0
    for path in sorted(p for d in ('t', 'examples', 'wanted') for p in glob.glob(f'{d}/*.slight')):
        with open(path, encoding='utf-8') as f:
            if re.search(r'^;+ differs: D\d+', f.read(), re.M):
                continue
        n += 1
        expected = path[:-len('.slight')] + '.expected'
        if '--write' in sys.argv:
            with open(expected, 'wb') as f:
                f.write(says(path))
        elif not os.path.exists(expected):
            bad.append(f'{path}: no .expected; `make oracle`')
        else:
            with open(expected, 'rb') as f:
                if f.read() != says(path):
                    bad.append(f'{path}: the first rs-slight does not print its .expected; `make oracle`, or a decision that says why')
    print(f'oracle: {n} programs')
    return bad


checks.main(sys.argv[1:], root=ROOT, ext='.slight', impl=('src/', 'lib/', 'Cargo.toml'), own={'oracle': check_oracle})
