# I/O

A process that calls `(io/sleep 100)` performs `(proc/io (io/sleep 100))`. The
loop submits the request to the host's completion queue, gets a ticket, and
records `ticket → (pid . k)` in `io` and the ticket in the process's
record. The process is now parked: it is in neither the run queue nor a
mailbox.

When `sched/poll` returns that ticket, `proc/deliver` wakes the process
with the result. If the process was killed meanwhile, the ticket had
already been cancelled and removed.

The loop polls at two moments: without waiting, whenever `sched/run`
returns `poll`; and with no time limit, when the run queue is empty. The
second is the only time the program is idle.

**Every ticket has an owner.** There is one completion queue and there
can be more than one loop polling it, because a process may call
`proc/run`. The loop submits with `(sched/submit s request)` and polls
with `(sched/poll s ms)`, and the queue records which scheduler each
ticket is for. A loop is given only its own. What finishes for another is
set aside until that one polls, and a wait with no time limit ends when
nothing of the caller's own is outstanding. When a scheduler is freed,
whatever it still had outstanding is cancelled.

Before this the inner loop was handed whatever finished. A ticket it had
not submitted was not in its `io` dictionary, so it was dropped, and the
outer process waiting for it waited for ever: `(error deadlock ...)` at
best. In the browser the ticket was the next key press. `io/submit` and
`io/poll` remain for code with no scheduler; their tickets are nobody's,
and `io/poll` gives only those.
