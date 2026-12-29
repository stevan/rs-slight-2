# perl5-son

- about: Perl, Sea of Nodes, optimizing, testing against an oracle
- read: 24 November 2026, for curly; commit 40e86a6
- source: `stevan/perl5-son`
- used by: curly, for its evidence and for thousands of its test programs

A translator from perl's compiled form to a Sea of Nodes graph, with a
memory model and a verifier.

**The warning.** Making the memory model checked took ten stages and four
audits. The last tried 847 new programs on graphs the verifier had passed,
and 111 gave wrong answers. Its own reading: the verifier proved the graph
well formed, and never that it was the program. curly took this as the
reason to have no optimizing middle.

**Lessons about working with agents**, which this workbench has kept:

- Six wrong compilations once passed every test, because the checks read
  the graph and none ran the program.
- A loop that ate its own input reported 986 of 986 passing when 857 were.
  Make a check fail on purpose before trusting it.
- Memory of what perl does was wrong twice in one fix. Run it.
