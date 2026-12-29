"""The mechanical checks every project shares: what the working rules
say, enforced rather than remembered. A project runs them through a file
of its own, t/checks.py, which says what its programs are called and
where its implementation is, and adds the checks only it needs:

    sys.path.insert(0, os.path.join(ROOT, 'workbench', 'tools'))
    import checks
    checks.main(sys.argv[1:], root=ROOT, ext='.lang',
                impl=('bin/', 'compiler/', 'runtime/', 'lib/'),
                own={'census': check_census})

An own check takes nothing and gives a list of failures, a line each. It
runs from the project's root, by its name or with all the others.
`make checks` runs them all; `make models` regenerates what the models
write.

  models    Every command in a model's docstring (a line that starts
            `python3 t/models/`, with `> file`) is run, and its output
            must equal the file. A file that was patched by hand, or a
            model that was changed without rerunning it, fails here.
            `--write` writes the files instead (make models).
  tests     Every program in t/, examples/ and docs/guide/code/ has a
            .expected and the other way round; a test that names a model
            (`t/models/x.py` in its comments) names one that exists and
            that lists the test's files.
  referee   Every referee in t/referee/ (an evaluator of the language
            written from the decisions, not the runtime) is run over
            every golden test, and must print the .expected, or say the
            program is outside what it covers (exit 3), which is skipped.
  commits   Every commit in a range (BASE..HEAD, default origin/main..HEAD)
            that touches the implementation names a decision
            (D12) or a plan step (step 3) in its subject, so that the
            change can be found from the log and the log from the
            change. `commit-msg FILE [--staged]` checks one message, for
            the git hook that `make hooks` installs.
  docs      Each program in docs/LANGUAGE.md and docs/guide/ (a code
            block marked with the language: ```lang for `.lang`) is run
            by t/run.sh, and prints what the ```output block after it
            says. A program with no such block fails; code that isn't a
            whole program goes in a block with no mark. From SMOL.
  steps     docs/PLAN.md's "Where the steps stand", the one table of each
            step's state: every row has a step and a state, no step is
            there twice, one at most is **next**, and CLAUDE.md's
            **Next:** names it. From curly, where the same fact was in
            five places and wrong in three.
  handoff   CLAUDE.md is loaded into every session, so it stays under
            `handoff` bytes (20,000 unless the project says). curly's
            reached 169,000.
  index     docs/INDEX.md, if there is one, is up to date (index.py).
  shared    No file in workbench/ was edited here (sync.py).
  wanted    Not a failure: how many of the programs the person wants
            (wanted/, PROCESS.md) don't run yet.
  blanks    Not a failure: how many blanks, `[fill: ...]`, are left in
            the project's documents.
"""

import glob
import os
import re
import subprocess
import sys

sys.dont_write_bytecode = True
import index
import sync

# The project's, set by main.
ROOT = IMPL = EXT = None
TEST_DIRS = ['t', 'examples', 'docs/guide/code']

def model_commands():
    """(model, args, path) for every regenerating command in every model."""
    out = []
    for model in sorted(glob.glob('t/models/*.py')):
        src = open(model).read()
        for line in src.splitlines():
            m = re.match(r'\s*python3 (t/models/\S+\.py)((?: \S+)*) > (\S+)$', line)
            if m:
                if m.group(1) != model:
                    out.append((model, None, f'{model} lists a command for {m.group(1)}'))
                else:
                    out.append((model, m.group(2).split(), m.group(3)))
    return out

def check_models(write=False):
    bad = []
    commands = model_commands()
    for model, args, path in commands:
        if args is None:
            bad.append(path)
            continue
        r = subprocess.run(['python3', '-I', model, *args], capture_output=True)
        if r.returncode != 0:
            bad.append(f'{model} {" ".join(args)}: exit {r.returncode}\n{r.stderr.decode()}')
            continue
        if write:
            open(path, 'wb').write(r.stdout)
        elif not os.path.exists(path):
            bad.append(f'{path}: not written; `make models`')
        elif open(path, 'rb').read() != r.stdout:
            bad.append(f'{path}: differs from what {model} writes; rerun it (`make models`), don\'t patch the file')
    models_without = [m for m in sorted(glob.glob('t/models/*.py')) if not any(c[0] == m for c in commands)]
    bad += [f'{m}: lists no command that writes a file' for m in models_without]
    print(f'models: {len(commands)} files from {len(set(c[0] for c in commands))} models' + (' written' if write else ''))
    return bad

def check_tests():
    bad = []
    listed = {path for _, _, path in model_commands() if path}
    for d in TEST_DIRS:
        for src in sorted(glob.glob(f'{d}/*{EXT}')):
            base = src[:-len(EXT)]
            if not os.path.exists(base + '.expected'):
                bad.append(f'{src}: no .expected')
            text = open(src).read()
            for model in set(re.findall(r't/models/\S+\.py', text)):
                if not os.path.exists(model):
                    bad.append(f'{src}: names {model}, which doesn\'t exist')
                elif src not in listed:
                    bad.append(f'{src}: names {model}, which doesn\'t list it')
        for exp in sorted(glob.glob(f'{d}/*.expected')):
            if not os.path.exists(exp[:-len('.expected')] + EXT):
                bad.append(f'{exp}: no {EXT} file')
    return bad

def check_referee():
    bad, ran, skipped = [], 0, 0
    referees = sorted(glob.glob('t/referee/*.py'))
    for ref in referees:
        for d in TEST_DIRS:
            for src in sorted(glob.glob(f'{d}/*{EXT}')):
                exp = src[:-len(EXT)] + '.expected'
                if not os.path.exists(exp):
                    continue
                r = subprocess.run(['python3', '-I', ref, src], capture_output=True)
                if r.returncode == 3:
                    skipped += 1
                elif r.returncode != 0:
                    bad.append(f'{ref} on {src}: exit {r.returncode}\n{r.stderr.decode()}')
                elif r.stdout != open(exp, 'rb').read():
                    bad.append(f'{ref} on {src}: the referee and the .expected disagree; one of them is wrong, and the decisions say which')
                else:
                    ran += 1
    print(f'referee: {len(referees)} referees, {ran} tests agree, {skipped} outside them')
    return bad

SUBJECT_OK = re.compile(r'\bD\d+\b|\bstep \d+\b', re.I)

def touches_impl(files):
    return any(f.startswith(IMPL) for f in files)

def check_message(subject, files, what):
    if touches_impl(files) and not SUBJECT_OK.search(subject):
        return [f'{what}: changes {", ".join(sorted({f.split("/")[0] for f in files if f.startswith(IMPL)}))}/ '
                f'but its subject names no decision (D12) or plan step (step 3): "{subject}"']
    return []

def in_project(files):
    """Of paths from the repository's root, the project's, from its own:
    a project may be a directory of a larger repository."""
    top = subprocess.run(['git', 'rev-parse', '--show-toplevel'], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()
    prefix = os.path.relpath(os.path.realpath(ROOT), os.path.realpath(top))
    prefix = '' if prefix == '.' else prefix + '/'
    return [f[len(prefix):] for f in files if f.startswith(prefix)]

def check_commits(rng):
    bad = []
    log = subprocess.run(['git', 'log', '--format=%H%x00%s', rng], capture_output=True, text=True, check=True).stdout
    for line in log.splitlines():
        sha, subject = line.split('\0')
        files = subprocess.run(['git', 'show', '--format=', '--name-only', sha], capture_output=True, text=True, check=True).stdout.splitlines()
        bad += check_message(subject, in_project(files), sha[:10])
    print(f'commits: {len(log.splitlines())} in {rng}')
    return bad

def check_commit_msg(path, staged):
    """Run before main changes directory: git gives a hook its paths, and
    sometimes its index, from the repository's root."""
    subject = next((l for l in open(path).read().splitlines() if l and not l.startswith('#')), '')
    files = subprocess.run(['git', 'diff', '--cached', '--name-only'], capture_output=True, text=True, check=True).stdout.splitlines() if staged else []
    return check_message(subject, in_project(files), 'this commit')

def doc_programs(path):
    """(line, program, output or None) for each block marked with the
    language. The output is the next block, with nothing between."""
    lines = open(path, encoding='utf-8').read().split('\n')
    blocks, i = [], 0
    while i < len(lines):
        m = re.match(r'```(\S*)\s*$', lines[i])
        if not m:
            i += 1
            continue
        j = i + 1
        while j < len(lines) and lines[j].rstrip() != '```':
            j += 1
        blocks.append((m.group(1), ''.join(l + '\n' for l in lines[i + 1:j]), i, j))
        i = j + 1
    out = []
    for k, (mark, body, start, end) in enumerate(blocks):
        if mark == EXT.lstrip('.'):
            after = blocks[k + 1] if k + 1 < len(blocks) else None
            joined = after and after[0] == 'output' and not any(l.strip() for l in lines[end + 1:after[2]])
            out.append((start + 1, body, after[1] if joined else None))
    return out

def check_docs():
    bad, files = [], []
    for doc in ['docs/LANGUAGE.md'] + sorted(glob.glob('docs/guide/*.md')):
        for line, program, output in doc_programs(doc) if os.path.exists(doc) else []:
            if output is None:
                bad.append(f'{doc}:{line}: a program with no output block after it')
                continue
            base = f'build/docs/{os.path.basename(doc)[:-3]}-{line}'
            os.makedirs('build/docs', exist_ok=True)
            open(base + EXT, 'w', encoding='utf-8').write(program)
            open(base + '.expected', 'w', encoding='utf-8').write(output)
            files.append(base + EXT)
    if files:
        r = subprocess.run(['./t/run.sh', *files], capture_output=True, text=True)
        if r.returncode != 0:
            bad.append('docs: a program (its name is the document and the line) does not print what the document says\n' + r.stdout + r.stderr)
    print(f'docs: {len(files)} programs run')
    return bad

STATES = ['built', 'begun', 'proposed', 'next', 'outlined']

def check_steps():
    text = open('docs/PLAN.md', encoding='utf-8').read() if os.path.exists('docs/PLAN.md') else ''
    m = re.search(r'^## Where the steps stand\n(.*?)(?=^## |\Z)', text, re.S | re.M)
    if not m:
        return []
    bad, state = [], {}
    for line in m.group(1).splitlines():
        if not line.startswith('|') or re.match(r'\|\s*(Step\s*\||:?-)', line):
            continue
        # A pipe inside a code span isn't a cell's end.
        cells = [c.strip() for c in re.sub(r'`[^`]*`', lambda c: c.group(0).replace('|', ' '), line).strip().strip('|').split('|')]
        key, st = cells[0].strip('`'), cells[-1].strip('*').lower()
        if not re.fullmatch(r'\d+[a-z]?', key):
            bad.append(f'docs/PLAN.md: the step table has a row whose step is {key!r}')
        elif st not in STATES:
            bad.append(f'docs/PLAN.md: step {key} is {st!r}, not one of {", ".join(STATES)}')
        elif key in state:
            bad.append(f'docs/PLAN.md: step {key} has two rows')
        state.setdefault(key, st)
    nexts = [k for k, st in state.items() if st == 'next']
    if len(nexts) > 1:
        bad.append(f'docs/PLAN.md: steps {", ".join(nexts)} are all next; one is')
    said = re.search(r'\*\*Next:\*\*(.*?)(?=\n\n|\Z)', open('CLAUDE.md', encoding='utf-8').read(), re.S) if os.path.exists('CLAUDE.md') else None
    named = re.findall(r'\bstep (\d+[a-z]?)\b', said.group(1)) if said and '[fill:' not in said.group(1) else None
    if named is not None and named[:1] != nexts[:1]:
        bad.append(f'CLAUDE.md: **Next:** names {"step " + named[0] if named else "no step"}, and docs/PLAN.md has {"step " + nexts[0] if nexts else "none"} as next')
    print(f'steps: ' + ', '.join(f'{list(state.values()).count(s)} {s}' for s in STATES if s in state.values()))
    return bad

def check_handoff(most):
    size = os.path.getsize('CLAUDE.md') if os.path.exists('CLAUDE.md') else 0
    if size > most:
        return [f'CLAUDE.md is {size} bytes, over {most}: every session loads it. Move the account of what was done to docs/STATUS-LOG.md']
    return []

def count_wanted():
    if os.path.isdir('wanted'):
        # One that library.py took may be a task still, with nothing written.
        left = sorted({os.path.splitext(os.path.basename(p))[0] for p in glob.glob('wanted/*')} - {'README'})
        print(f'wanted: {len(left)} programs don\'t run yet' + (f': {", ".join(left)}' if left else ''))

def count_blanks():
    left = []
    for doc in ['CLAUDE.md', 'README.md'] + sorted(glob.glob('docs/*.md')):
        n = open(doc).read().count('[fill:') if os.path.exists(doc) else 0
        if n:
            left.append(f'{doc} {n}')
    if left:
        print(f'blanks: left to fill in: {", ".join(left)}')

def report(what, bad):
    for b in bad:
        print(f'FAIL {b}')
    print(f'{what}: {len(bad)} failed')
    sys.exit(1 if bad else 0)

def main(argv, root, ext, impl, test_dirs=None, own=None, handoff=20000):
    global ROOT, EXT, IMPL, TEST_DIRS
    ROOT, EXT, IMPL = os.path.abspath(root), ext, tuple(impl)
    TEST_DIRS = test_dirs or TEST_DIRS
    own = own or {}
    what = argv[0] if argv else 'all'
    if what == 'commit-msg':
        report(what, check_commit_msg(argv[1], '--staged' in argv))
    os.chdir(ROOT)
    shared = {'models': lambda: check_models('--write' in argv), 'tests': check_tests,
              'referee': check_referee, 'docs': check_docs, 'steps': check_steps,
              'handoff': lambda: check_handoff(handoff), 'index': index.check, 'shared': sync.check}
    taken = set(own) & (set(shared) | {'commits', 'commit-msg', 'all'})
    if taken:
        sys.exit(f'checks: a shared check has that name already: {", ".join(sorted(taken))}')
    if what == 'commits':
        upstream = subprocess.run(['git', 'rev-parse', '--verify', '-q', 'origin/main'], capture_output=True).returncode == 0
        bad = check_commits(argv[1] if len(argv) > 1 else 'origin/main..HEAD' if upstream else 'HEAD')
    elif what == 'all':
        bad = [b for check in [*shared.values(), *own.values()] for b in check()]
        count_wanted()
        count_blanks()
        sync.notice()
    elif what in shared or what in own:
        bad = {**shared, **own}[what]()
    else:
        sys.exit(f'{__doc__}\nThis project\'s own: {", ".join(own) or "none"}')
    report(what, bad)
