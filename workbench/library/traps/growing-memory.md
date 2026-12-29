# Memory that grows while nothing more is held

- where: collectors, and anything that decides when to collect
- met in: a64-slight (November 2026), rs-slight (December 2026)

A program whose live data stays the same takes more and more memory,
because growing the heap doesn't bring a collection any closer.

- In rs-slight, 381 live cells reached 432 MB after four million turns of
  a loop. The heap grew by half whenever one step needed more than was
  free, and nothing arranged a collection afterwards. Now it ends at
  126 KB.
- In a64-slight a process's heap followed what it had allocated, not what
  it held, and one that went quiet never collected.

**A test that finds it**: run a loop a thousand times and a million, and
compare the sizes. Don't compare with a fixed number, which moves whenever
the libraries do. Make the loop's steps uneven, some needing far more than
others.
