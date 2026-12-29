#!/usr/bin/env python3
"""Look things up in workbench/library/, whose README.md says what's
there.

    python3 workbench/tools/library.py [WORD ...]
        Every page, or those whose title or first lines have all the
        words: `library.py maps sorting`, `library.py ordinary`.
    python3 workbench/tools/library.py take NAME
        Copy a program's task into wanted/, with its input and output
        named as t/run.sh wants them. The program is for you to write.
    python3 workbench/tools/library.py check
        Fail on a page that isn't laid out as README.md says, or a
        program whose python.py doesn't print its output. The workbench's
        own tests run it.
"""

import glob
import os
import re
import shutil
import subprocess
import sys
import tempfile

LIBRARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'library')
MUST = {'programs': ('kind', 'needs', 'from', 'ran'), 'prior-art': ('about', 'read', 'source', 'used by'), 'traps': ('where', 'met in')}
MAY = {'programs': ('fails',), 'prior-art': (), 'traps': ()}
KINDS = ('ordinary', 'showpiece', 'benchmark')


def pages(library=LIBRARY):
    """(part, name, path) of each page."""
    for part in MUST:
        for path in sorted(glob.glob(os.path.join(library, part, '*' + ('/task.md' if part == 'programs' else '.md')))):
            name = os.path.basename(os.path.dirname(path) if part == 'programs' else path[:-3])
            yield part, name, path


def head(path):
    """A page's title, and the `- key: value` lines under it."""
    with open(path, encoding='utf-8') as f:
        blocks = f.read().split('\n\n')
    title = blocks[0][2:].strip() if blocks[0].startswith('# ') else ''
    keys = {}
    for line in blocks[1].split('\n') if len(blocks) > 1 else []:
        m = re.match(r'- ([a-z ]+): (.+)$', line)
        if m:
            keys[m.group(1)] = m.group(2)
    return title, keys


def find(words):
    part_now = None
    for part, name, path in pages():
        title, keys = head(path)
        text = ' '.join([part, name, title, *keys.values()]).lower()
        if not all(w.lower() in text for w in words):
            continue
        if part != part_now:
            print(('' if part_now is None else '\n') + f'{part}/')
            part_now = part
        kind = f' ({keys["kind"]})' if 'kind' in keys else ''
        print(f'  {name}: {title}{kind}\n      {keys.get("needs") or keys.get("about") or keys.get("where")}')
    if part_now is None:
        sys.exit('nothing in the library has all of those words')


def take(name):
    source = os.path.join(LIBRARY, 'programs', name)
    if not os.path.exists(os.path.join(source, 'task.md')):
        sys.exit(f'library: no program called {name}; `library.py ordinary` lists some')
    os.makedirs('wanted', exist_ok=True)
    there = glob.glob(os.path.join('wanted', glob.escape(name) + '.*'))
    if there:
        sys.exit(f'library: {there[0]} is there already')
    for file, ending in (('task.md', '.md'), ('input', '.stdin'), ('args', '.args'), ('output', '.expected')):
        if os.path.exists(os.path.join(source, file)):
            shutil.copyfile(os.path.join(source, file), os.path.join('wanted', name + ending))
    print(f'wanted/{name}.md: the task. Write it beside that, as you\'d want to write it.')


def run(folder):
    """What python.py prints, in an empty directory."""
    args, path = [], os.path.join(folder, 'args')
    if os.path.exists(path):
        with open(path, encoding='utf-8') as f:
            args = f.read().split()
    given = os.path.join(folder, 'input')
    with tempfile.TemporaryDirectory() as tmp, open(given if os.path.exists(given) else os.devnull, 'rb') as stdin:
        r = subprocess.run([sys.executable, '-I', os.path.join(os.path.abspath(folder), 'python.py'), *args],
                           cwd=tmp, stdin=stdin, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=30)
    return r.stdout


def check(library=LIBRARY):
    bad, n = [], 0
    for part, name, path in pages(library):
        n += 1
        title, keys = head(path)
        where = os.path.relpath(path, os.path.dirname(library))
        if not title:
            bad.append(f'{where}: no title')
        bad += [f'{where}: no `- {k}:` line' for k in MUST[part] if k not in keys]
        bad += [f'{where}: `- {k}:` is not one of its lines' for k in keys if k not in MUST[part] + MAY[part]]
        if part == 'programs':
            folder = os.path.dirname(path)
            if keys.get('kind') not in KINDS:
                bad.append(f'{where}: its kind is not one of {", ".join(KINDS)}')
            missing = [f for f in ('output', 'python.py') if not os.path.exists(os.path.join(folder, f))]
            bad += [f'{where}: no {f} beside it' for f in missing]
            if not missing:
                with open(os.path.join(folder, 'output'), 'rb') as f:
                    if run(folder) != f.read():
                        bad.append(f'{where}: python.py does not print output')
    listed = {os.path.join(library, 'programs', name) for part, name, _ in pages(library) if part == 'programs'}
    for folder in glob.glob(os.path.join(library, 'programs', '*')):
        if folder not in listed:
            bad.append(f'{os.path.relpath(folder, os.path.dirname(library))}: no task.md')
    print(f'library: {n} pages')
    return bad


def main(argv):
    if argv[:1] == ['check'] and len(argv) == 1:
        bad = check()
        for b in bad:
            print(f'FAIL {b}')
        sys.exit(1 if bad else 0)
    elif argv[:1] == ['take'] and len(argv) == 2:
        take(argv[1])
    elif argv and argv[0].startswith('-'):
        sys.exit(__doc__)
    else:
        find(argv)


if __name__ == '__main__':
    main(sys.argv[1:])
