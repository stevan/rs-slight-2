# What `sched/run` returns

| Value | Meaning | What the loop does |
|---|---|---|
| `(pid effect k)` | a process performed an effect the host does not handle | `proc/effect` |
| `poll` | I/O is outstanding, and 64 process switches have passed | check for completions without waiting, then carry on |
| `()` | the run queue is empty | wait for I/O if any is outstanding; otherwise finish |

The `poll` return exists because the hot path never comes back to Slight by
itself. Without it, two processes exchanging messages would starve every
timer and key press.
