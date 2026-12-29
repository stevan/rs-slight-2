# rs-slight-2

A small Lisp built on one-shot continuations, interpreted by a register
machine in Rust that keeps its memory small. It's the second
[rs-slight](https://github.com/stevan/rs-slight), built from the first
one's documents with the
[esoteric-language-workbench](https://github.com/stevan/esoteric-language-workbench).

`docs/PLAN.md` says what's built. `wanted/` has the programs it's meant to
run and doesn't yet, and `examples/` those it does.

You need Rust, Python 3 and a C linker. `make test` runs everything; the
first time, it builds the first rs-slight to check against.

Claude, an AI agent, writes it to my design: it proposes and builds, I
decide, and [`docs/DECISIONS.md`](docs/DECISIONS.md) records which is
which.
