# Brief for a builder

The prompt, with N the step:

    Build step N of docs/PLAN.md. Read CLAUDE.md, docs/briefs/builder.md
    and the step, then the pages it names, and nothing else until you need
    it. There's no one to ask.

## What to do

1. Write the step's tests first, in `t/`, numbered as the step says, small
   and named for what they show. `make oracle` writes what they must print.
   Look at each `.expected`: if it surprises you, that's the language.
2. Build it. Run single tests while you work, and pipe long output through
   `tail`. Don't print whole files you've just written.
3. When the wanted programs the step names run as they're written, `git mv`
   each, with its `.expected` and `.stdin`, to `examples/`.
4. `make test` and `make stress` pass.
5. Say what's new in `docs/LANGUAGE.md`, briefly, with a program or two.
   Mark the step built and the next one next in `docs/PLAN.md`, and move
   `CLAUDE.md`'s Status.
6. Commit, naming the step.

A choice the pages don't settle is a default: take the simplest, and write
it in `docs/DECISIONS.md` with what you rejected. If the same failure beats
you twice, stop, commit nothing broken, and report it.

## What to report

In under 200 words: what runs, what you tested and what you didn't, each
default you took, and anything a later step should know. No summary of the
code.
