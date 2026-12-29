# slight, again

A small Lisp built on one-shot continuations, interpreted by a register
machine in Rust that keeps its memory small. This is the second rs-slight,
built from the first one's documents with the workbench's method.

## What it's for

Programs made of processes that send each other messages, and the ordinary
work around them: text, tables of things, sums. The programs in `wanted/`
are what that means, and the first rs-slight runs them all.

## Status

**What a person can do with it now:** run programs of functions, lists,
numbers, text, dictionaries, standard input, handlers, `match` and processes
that send each other messages, `examples/ring` and `examples/word-count`
among them.

**Next:** step 5, records and generic functions. It gets `shapes`, `expr`
and `account` running.

Keep this to a few lines. The account of a step is a row in
`docs/COSTS.md`.

## Where to look

Read what your brief names and nothing else. Search the rest.

| Question | Read |
|---|---|
| What's next, and what does it need? | `docs/PLAN.md` |
| Why is it so? | `docs/DECISIONS.md` |
| How did the first one do it? | `docs/reference/README.md`, then the one page |
| What does this one do? | `docs/LANGUAGE.md` |
| Has another project met this bug? | `workbench/library/traps/` |

## Rules

- **Only what a wanted program uses** (D4). A builtin, a form or an option
  that none of them needs isn't built, however easy.
- **Expected output comes from the first rs-slight, never from this one**
  (D2). Write the test program, then `make oracle`. If the two differ,
  this one is wrong, unless a decision says otherwise.
- **Don't look for the first one's source** (D3), here, on GitHub or from
  memory.
- **Memory first, then speed.** Anything that can pile up in a program
  that runs for ever is a bug.
- Every step ends with `make test` and `make stress` passing.
- A wanted program that runs as it's written moves to `examples/` with its
  `.expected` and `.stdin`. Nobody changes one to make it run.
- After two attempts at the same failure, stop and report it.
- A commit names its step or decision: `step 2: handlers (D5)`.
- `workbench/` is shared: don't edit it. What another project would want
  goes in `to-workbench/` (`workbench/README.md`).
- Say what was tested and how, and what wasn't.

## Code

- Rust, no dependencies (D5). No warnings from clippy.
- Four spaces an indent. Comments say why, not what.
- State in a slight program is a loop's arguments; nothing is mutated.

## Commands

`make test` runs everything, `make stress` the golden tests under a
collection every 64 steps, `t/run.sh t/010-x.slight` one test. The
`Makefile`'s first lines have the rest.
