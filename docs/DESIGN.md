# Design

The design is the first rs-slight's, in [`reference/`](reference/README.md),
except where [`DECISIONS.md`](DECISIONS.md) says otherwise. This page is
for what differs, and for what's open.

## Goals

- Small memory, then speed.
- Continuations cheap enough to build processes, errors and generators on.
- Useful for the programs in `wanted/`, and simple.

## Non-goals, for now

The terminal, the browser, reloading code, stack traces, files, timers and
preemption. No wanted program uses them.

## Open questions

None yet. Defaults are marked in `DECISIONS.md`.
