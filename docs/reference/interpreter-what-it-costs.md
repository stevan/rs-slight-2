# What it costs

Figures from a release build on x86-64 Linux:

| | |
|---|---|
| Resident memory, idle, all libraries loaded | about 3.2 MB |
| A pair | 9 bytes |
| A string | its bytes, plus 13 |
| A parked continuation | about 10 cells for a simple process |
| A call | one cell per argument, plus a four-cell frame that is freed at once |
| A machine step | 10 to 15 ns |
