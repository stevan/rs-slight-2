# Timers

`(proc/after ms to msg)` sends a message later. Like monitors, timers are
in the Rust half, and like monitors they were not at first.

```
Sched
  timers    sleep ticket → (where to send, what to send)
  timed     pid → the timers that will send to it, or to an address of its
```

**Setting one** submits an ordinary sleep to the host's I/O queue and
records the ticket in `timers`. The ticket is the timer a program holds,
and `proc/cancel` removes the entry and cancels the ticket.

**Firing.** The Slight loop still does the polling, since that is where
the machine waits. But `sched/poll` asks about each sleep that ends, and
if it was a timer's, the message is delivered there and then and
`sched/poll` gives `#true`, which the loop takes to mean "go round
again". A timer's sleep belongs to its scheduler like any other ticket
(see I/O, below): one that ends while an inner `proc/run` is waiting is
kept, and sends when the outer loop next polls, which is the first moment
anything of the outer scheduler's could run.

**A timer belongs to whoever will read its message**, not to whoever set
it: `timed` is keyed by that process, and `sched/kill` cancels what it
finds there. Without that, a timer for a process that has ended would
hold up the end of the program until it fired. For the same reason the
loop asks `(sched/timers s)` before deciding that nothing is left to wait
for, and timers with nobody to tell are dropped at that moment and
before each collection.

**A timer names an address by slot**, as a monitor does, and does not keep
it alive.

**Why they moved.** The first version kept each timer in the loop's `io`
dictionary and in a field of its reader's record. Setting one and taking
it back were two trips through the loop and a good deal of list and
dictionary work, and `proc/ask-within` cost about 1,250 machine steps
against 294 for `proc/ask`. It cost 365 once they had moved, and 346 now
that the loop is written with `match`; and a process record is
back to five fields.
