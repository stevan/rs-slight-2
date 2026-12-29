# Opal

- about: Perl, interpreters, scope
- read: 24 November 2026, for curly; commit 438994d
- source: `stevan/pp`
- used by: curly, for its design notes and a few example programs

A three-week proof of concept in TypeScript: a copy of perl's own operation
tree, run over a stack of values.

**Worth taking: the notes.** `docs/DESIGN.md` says the biggest difference
from perl is having a syntax tree at all, since that's where types can be
checked. It also treats perl as a partial reference, to "reduce decision
fatigue and remove the temptation of Second System Syndrome". curly made
that a rule. `docs/HISTORY.md` has a 2007 conversation about how few
primitives Perl could stand on.

**Not to copy**

- The parser had no precedence, so `10 - 2 - 3` was 11, and no positions
  for its errors.
- Variables were found by name through the callers' frames, which is
  dynamic scope by accident.
