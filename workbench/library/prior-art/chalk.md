# Chalk

- about: Perl, parsing, subsets of a language, typed intermediate forms
- read: 24 November 2026, for curly; commit 93c01e4
- source: <https://github.com/stevan/chalk>, by perigrin
- used by: curly, whose list of what's in and out began from Chalk's

A compiler for a subset of Perl, written in Perl. The parser it was built
around, an Earley parser with a deliberately ambiguous grammar, was paused
by then, and perl's own parser fed it instead.

**Worth taking**

- `docs/chalk-grammar-spec.md`, a real specification of a Perl subset, and
  `docs/chalk-bootstrap.bnf`, its grammar.
- `lib/Chalk/Grammar/Perl/PrecedenceTable.pm`, a tested reading of Perl's
  operator precedence.

**What it warns about**

- The general parser took 126 seconds and 609 MB for 15 KB of source.
- Eight special cases for list operators without brackets were taken back
  out. The lesson recorded there: "precedence levels are for operator
  binding, not for parser state".
