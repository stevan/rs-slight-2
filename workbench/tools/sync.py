#!/usr/bin/env python3
"""Keep a project's shared folder, workbench/, the same as the
workbench's.

In a project:

    python3 workbench/tools/sync.py check
        Fail if a shared file was edited, added or removed here. `make
        checks` runs it.
    python3 workbench/tools/sync.py update [--from WHERE] [--ref REF] [--force]
        Replace the folder with the workbench's newest, or with REF (a
        branch, a tag or a commit). Refuses when something here was
        edited, naming it, unless --force, which drops the edits.

In a clone of the workbench itself:

    python3 workbench/tools/sync.py install DIR
        Give a project that exists the shared folder, and nothing else.
    python3 workbench/tools/sync.py start DIR
        install, and the starting files (start/) that DIR doesn't have.
        It never overwrites a file.
    python3 workbench/tools/sync.py collect PROJECT [PART ...]
        Bring in what a project offers: the files of its to-workbench/,
        laid out as they'd be in workbench/. PROJECT is a directory or a
        repository's address, and PART is where the wanted ones start
        (`library/traps`). Nothing in them is run, and nothing is
        committed: `git diff` shows what came, for a person to review.

workbench/MANIFEST says where a project's copy came from, at which
commit, and what each file's bytes were. The workbench's own folder has
none: it is the source, and is meant to be edited.
"""

import argparse
import hashlib
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SOURCE = 'https://github.com/stevan/esoteric-language-workbench'
FOLDER = 'workbench'
OFFER = 'to-workbench'
MANIFEST = 'MANIFEST'


def files_in(folder):
    """Every file under folder, by its path from there; what Python and
    the Finder leave behind isn't anyone's edit."""
    out = []
    for base, dirs, names in os.walk(folder):
        dirs[:] = sorted(d for d in dirs if d != '__pycache__')
        out += [os.path.relpath(os.path.join(base, n), folder) for n in names if n != '.DS_Store']
    return sorted(out)


def digest(path):
    with open(path, 'rb') as f:
        return hashlib.sha256(f.read()).hexdigest()


def read_manifest(folder):
    """({'from': ..., 'commit': ...}, {path: digest}), or None."""
    path = os.path.join(folder, MANIFEST)
    if not os.path.exists(path):
        return None
    head, files = {}, {}
    with open(path, encoding='utf-8') as f:
        for line in f.read().splitlines():
            key, _, rest = line.partition(' ')
            if key in ('from', 'commit'):
                head[key] = rest
            elif len(key) == 64:
                files[rest.strip()] = key
    return head, files


def write_manifest(folder, source, commit):
    lines = ['Written by workbench/tools/sync.py; do not edit.', f'from {source}', f'commit {commit}', '']
    lines += [f'{digest(os.path.join(folder, p))}  {p}' for p in files_in(folder) if p != MANIFEST]
    with open(os.path.join(folder, MANIFEST), 'w', encoding='utf-8') as f:
        f.write('\n'.join(lines) + '\n')


def edits(folder, listed):
    here = {p: digest(os.path.join(folder, p)) for p in files_in(folder) if p != MANIFEST}
    return ([f'{p}: edited here' for p in here if p in listed and here[p] != listed[p]]
            + [f'{p}: added here' for p in here if p not in listed]
            + [f'{p}: removed here' for p in listed if p not in here])


def is_source(folder):
    """The workbench's own folder: no manifest, and start/ beside it."""
    real = os.path.realpath(folder)
    return (not os.path.exists(os.path.join(real, MANIFEST))
            and os.path.exists(os.path.join(os.path.dirname(real), 'start', 't', 'checks.py')))


def check(folder=HERE):
    """The failures, for checks.py and for `check`."""
    found = read_manifest(folder)
    if found is None:
        if is_source(folder):
            print('shared: this is the workbench\'s own folder')
            return []
        return [f'{FOLDER}/{MANIFEST} is missing, so nothing says what the shared files should be; '
                f'`python3 {FOLDER}/tools/sync.py update --force` puts them back']
    head, listed = found
    bad = [f'{FOLDER}/{e}; a shared file is the workbench\'s: if every project would want the change, move it '
           f'to {OFFER}/, and if not, to a file of your own' for e in edits(folder, listed)]
    print(f'shared: {len(listed)} files from {head["from"]} at {head["commit"][:10]}')
    return bad


def offered(project):
    """({path: 'new', 'changed' or 'same'}) of a project's to-workbench/,
    against the shared folder beside it or, in collect, this one."""
    folder = os.path.join(project, OFFER)
    out = {}
    for p in files_in(folder) if os.path.isdir(folder) else []:
        mine = os.path.join(HERE, p)
        out[p] = 'new' if not os.path.exists(mine) else 'same' if digest(mine) == digest(os.path.join(folder, p)) else 'changed'
    return out


def notice(project='.'):
    """What checks.py says of it; never a failure."""
    found = offered(project)
    waiting = [p for p, how in found.items() if how != 'same']
    done = [p for p, how in found.items() if how == 'same']
    if waiting:
        print(f'{OFFER}/: {len(waiting)} files to send back')
    if done:
        print(f'{OFFER}/: in the workbench now, and can go: {", ".join(done)}')


def collect(a):
    if not is_source(HERE):
        sys.exit('sync: run this from a clone of the workbench')
    with tempfile.TemporaryDirectory() as tree:
        project = a.project
        if not os.path.isdir(project):
            git('init', '-q', tree)
            git('fetch', '-q', '--depth', '1', project, 'HEAD', cwd=tree)
            git('checkout', '-q', 'FETCH_HEAD', cwd=tree)
            project = tree
        found = {p: how for p, how in offered(project).items() if not a.part or any(p.startswith(x) for x in a.part)}
        for p in found:
            # A link could bring in a file from anywhere on this machine.
            path = os.path.join(project, OFFER, p)
            if os.path.realpath(path) != os.path.join(os.path.realpath(project), OFFER, p):
                sys.exit(f'sync: {OFFER}/{p} is a link; nothing was brought in')
        for p, how in found.items():
            print(f'  {how:8}{p}')
            if how != 'same':
                os.makedirs(os.path.dirname(os.path.join(HERE, p)), exist_ok=True)
                shutil.copyfile(os.path.join(project, OFFER, p), os.path.join(HERE, p))
    n = sum(how != 'same' for how in found.values())
    print(f'{n} files brought into {FOLDER}/. Read them, run `make test`, and say in the commit where they came from.' if n
          else f'nothing new in {a.project}/{OFFER}/')


def git(*args, cwd=None):
    r = subprocess.run(['git', *args], cwd=cwd, capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(f'sync: git {args[0]} failed: {r.stderr.strip()}')
    return r.stdout.strip()


def fetch(source, ref, into):
    """The workbench's tree at ref, in `into`; its commit."""
    git('init', '-q', into)
    git('fetch', '-q', '--depth', '1', source, ref, cwd=into)
    git('checkout', '-q', 'FETCH_HEAD', cwd=into)
    if not os.path.exists(os.path.join(into, FOLDER, 'tools', 'sync.py')):
        sys.exit(f'sync: {source} at {ref} has no {FOLDER}/tools/sync.py')
    return git('rev-parse', 'HEAD', cwd=into)


def put(tree, project, source, commit):
    """tree's shared folder in the project's, in one rename, so that a
    failure half way leaves the old one."""
    new = os.path.join(project, FOLDER + '.new')
    old = os.path.join(project, FOLDER + '.old')
    now = os.path.join(project, FOLDER)
    for d in (new, old):
        shutil.rmtree(d, ignore_errors=True)
    shutil.copytree(os.path.join(tree, FOLDER), new, ignore=shutil.ignore_patterns('__pycache__', '.DS_Store'))
    write_manifest(new, source, commit)
    if os.path.exists(now):
        os.rename(now, old)
    os.rename(new, now)
    shutil.rmtree(old, ignore_errors=True)


def update(a):
    if is_source(HERE):
        sys.exit('sync: this is the workbench\'s own folder; there is nothing to update it from')
    head, listed = read_manifest(HERE) or ({}, None)
    changed = edits(HERE, listed) if listed is not None else [f'{MANIFEST}: missing']
    if changed and not a.force:
        sys.exit('sync: not updated, since these would be lost (--force drops them):\n  ' + '\n  '.join(changed))
    source = getattr(a, 'from') or head.get('from', SOURCE)
    with tempfile.TemporaryDirectory() as tree:
        commit = fetch(source, a.ref, tree)
        put(tree, os.path.dirname(HERE), source, commit)
    new = read_manifest(HERE)[1]
    moved = sorted(p for p in set(new) | set(listed or {}) if new.get(p) != (listed or {}).get(p))
    print(f'{FOLDER}/: {head.get("commit", "nothing")[:10]} to {commit[:10]}, {len(moved)} files changed')
    for p in moved:
        print(f'  {p}')


def install(a, starting=False):
    root = os.path.dirname(os.path.realpath(HERE))
    if not is_source(HERE):
        sys.exit('sync: run this from a clone of the workbench')
    if git('status', '--porcelain', '--', FOLDER, 'start', cwd=root):
        sys.exit(f'sync: {FOLDER}/ or start/ has changes not committed; a project has to come from a commit')
    project = os.path.abspath(a.dir)
    if os.path.exists(os.path.join(project, FOLDER)):
        sys.exit(f'sync: {project} has a {FOLDER}/ already; run `update` there')
    os.makedirs(project, exist_ok=True)
    put(root, project, SOURCE, git('rev-parse', 'HEAD', cwd=root))
    print(f'{project}/{FOLDER}/: the shared files')
    if starting:
        for p in files_in(os.path.join(root, 'start')):
            to = os.path.join(project, p)
            if os.path.lexists(to):
                print(f'  {p}: there already, left alone')
                continue
            os.makedirs(os.path.dirname(to), exist_ok=True)
            shutil.copy2(os.path.join(root, 'start', p), to)
            print(f'  {p}')


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest='what', required=True)
    sub.add_parser('check')
    p = sub.add_parser('update')
    p.add_argument('--from')
    p.add_argument('--ref', default='main')
    p.add_argument('--force', action='store_true')
    for name in ('install', 'start'):
        sub.add_parser(name).add_argument('dir')
    p = sub.add_parser('collect')
    p.add_argument('project')
    p.add_argument('part', nargs='*')
    a = parser.parse_args()
    if a.what == 'check':
        bad = check()
        for b in bad:
            print(f'FAIL {b}')
        sys.exit(1 if bad else 0)
    elif a.what == 'update':
        update(a)
    elif a.what == 'collect':
        collect(a)
    else:
        install(a, starting=a.what == 'start')


if __name__ == '__main__':
    main()
