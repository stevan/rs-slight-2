# Why it is split this way

The scheduler was first written entirely in Slight, with the run queue and
mailboxes as immutable data threaded through the loop. That version is
simpler to describe, and `examples/scheduler.slight` is a miniature of it.

Profiling it showed two things. Nine machine steps in ten went on
scheduling, about 820 per message. And the garbage those steps produced
was what made the collector's cost grow with the number of live processes:
with 100,000 parked processes, nearly half the run time was collection.

Moving only the four hot effects of the time to Rust brought a message down to about 90
steps, nearly all of them the program's own, and the collector's share on
the same benchmark from 47% to about a quarter of a much shorter run.

| Ring benchmark | All in Slight | Hot path in Rust |
|---|---|---|
| 1,000 actors, 100,000 messages | 1.6 s | 0.15 s |
| 10,000 actors, 1,000,000 messages | 17 s | 1.5 s |
| 100,000 actors, 1,000,000 messages | 30 s | 3.3 s |

What was given up:

- The hot path is no longer written in the language. How `proc/send` and `proc/recv`
  schedule cannot be changed from Slight; everything rare still can.
- One piece of mutable state now exists outside the language.
- The idea of "a process" is split across two files that must agree.
