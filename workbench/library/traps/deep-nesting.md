# Deep nesting runs off the host's stack

- where: readers, printers, comparisons and evaluators that call themselves once a level
- met in: the calculator (November 2026), its interpreter version (November 2026), curly (November 2026), rs-slight (December 2026)

A program, or a value a program builds, can nest as deep as it likes. The
host's stack can't. The program ends in the host's words, or without any,
and nothing in the language can catch it.

- In rs-slight, text nested 50,000 deep killed the process, and so did
  writing or comparing a list a program had nested a million deep.
- In the calculator, clang also refuses C nested more than 256 brackets
  deep, so the limit came from the compiler's output.

**Instead**, decide how deep each may go. For data, a loop that keeps its
own list of what's left to do has no limit. For code a fixed limit is
fine, if it's an error with a position.

**A test that finds it**: nest 1,000, 20,000 and 100,000 deep, in the
source and in a value, then read, print, compare and copy it.
