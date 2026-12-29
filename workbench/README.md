# workbench/

The files every project shares, from
[esoteric-language-workbench](https://github.com/stevan/esoteric-language-workbench).

**In a project, don't edit them here.** `make checks` fails if one
changed. Something only your project needs goes in a file of your own, and
a check goes in `t/checks.py`. To get what's new:

```bash
make workbench-update
```

## Sending something back

A lesson, a better tool, a page for the library: put it in `to-workbench/`
at the project's root, laid out as it would be here. A changed copy of
`tools/checks.py` goes to `to-workbench/tools/checks.py`, and a new trap to
`to-workbench/library/traps/its-name.md`. `make checks` says how many
files are waiting. Push it, and that's all a project does.

In a clone of the workbench, someone brings them in, from a directory or a
repository's address, and reviews them as any other change:

```bash
python3 workbench/tools/sync.py collect https://github.com/stevan/curly
```

After the next update, `make checks` in the project says which can go.

## What's here

| | |
|---|---|
| `method/PROCESS.md` | How the work is done, and why |
| `method/golden-tests.md` | Where expected output comes from, and what keeps a test the same every time |
| `method/test-models.md` | Small programs that work out what a test should print |
| `method/MODELS.md` | Which size of AI model for which task |
| `tools/checks.py` | The checks every project runs, called by its own `t/checks.py` |
| `tools/decisions/` | A browser for a decision log, the documents beside it, and where each step stands |
| `library/` | Programs a language might run, prior art, and bugs that recur; its README says how to use it |
| `tools/library.py` | Searches the library, and takes a program from it into `wanted/` |
| `tools/index.py` | An index of the documents, for when they're too long to read |
| `tools/sync.py` | Installs, updates and guards this folder, and collects what projects send back |
| `MANIFEST` | In a project: which version this is, and what each file should be |

These files are under the MIT License, in `LICENSE` beside this file,
whatever licence the project has.
