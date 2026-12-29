# Who owns what

| | Rust (`sched.rs`) | Slight (`Process.slight`) |
|---|---|---|
| Run queue | yes | |
| Mailboxes | yes | |
| Who is waiting in `proc/recv` | yes | |
| Parent, joiners, unclaimed children | | yes |
| I/O tickets | | yes |
| Next pid; process 1's result | | yes |
| Which pids are alive | a set | the keys of the process table |
| Addresses: their mailboxes, owners and readers | yes | |
| Monitors: who is to be told of whose end | yes | |
| When a process has ended, and its result | | yes |
| Timers: what each will send, and to whom | yes | |

Slight reaches the Rust half through these builtins:

| | |
|---|---|
| `(sched/new share)` | make a scheduler; `share` is the steps a process may take in a turn, or `()` |
| `(sched/run s)` | run until a cold effect, as above |
| `(sched/spawn s pid thunk)` | register a process and queue it |
| `(sched/resume s pid k value)` | queue a continuation at the front, so it goes next |
| `(sched/wake s pid k value)` | queue it at the back |
| `(sched/kill s pid result)` | forget a process, and tell its monitors `(exit pid result)` |
| `(sched/preempt)` | stop the running process here and put it at the back of the queue, performing nothing |
| `(sched/joined? s pid)` | whether one of the join-several functions is waiting for a process |
| `(sched/timers s)` | how many timers are waiting to send, after dropping those with nobody to tell |
| `(sched/free s)` | discard the scheduler |

### The Rust half

```
Sched
  queue     entries of (pid, start thunk) or (pid, continuation, value)
  procs     pid → { mailbox, receiver }
  current   the pid running now
  share     how many steps a turn may take, if there is a limit
  began     the step at which this turn began
  serial    which scheduler this is, of all the machine has made
  addrs     slot → { owner, mailbox, receiver, made }
  monitors  monitor → (the pid watched, where to tell)
  watched   pid → the monitors watching it
```

`receiver` is the continuation of a process parked in `proc/recv`, or `()`. A
mailbox is only allocated when a message has to wait, since most processes
have an empty one most of the time.

Killing a process removes it from `procs`. Entries of its still in the
queue are not searched for; they are skipped when their turn comes, because
their pid is no longer alive. Pids are never reused.

### Stopping a process inside handlers

A process that performs an effect is cut off from the scheduler at one
place: `perform` detaches the segment on top, and the nearest handler gets
it. A process in a `try` is two segments or more above the scheduler, so
that is not a way to stop it from outside: the `try` would be handed an
effect it never asked for.

`detach_process` in `src/machine.rs` takes everything above the nearest
scheduler at once, as one continuation:

```
 k:  the frames running now
 m:  (try's handler . k1) → (scheduler . k2) → below

 becomes   CONT (k . EXT (scheduler . segments))     segments: (try's handler . k1)
 and leaves   k: k2    m: below
```

The cells of `m` have one owner, so they are cut off and later joined on
again as they are; nothing is copied, and no handler hears of it. Both
walk the segments in between, so it costs by how many handlers the process
is inside (about 10 ns for each), and not by how deep its calls are. A
process directly under its scheduler gives the one-cell continuation it
always did.

Only the queue ever holds a continuation of several segments. Every effect
still gives the Slight loop one of a single segment.

### A share of steps

`(proc/run thunk 4096)` gives each process a share of 4,096 machine steps
for a turn. The machine's run loop compares its count of steps with
`next_tick` before each one, which is how it notices ctrl-c, and does
nothing else for a program that asked for no share. At a tick it looks
down `m` for schedulers whose process has had its share, and stops that
process as above. `(sched/preempt)` does the same on request, for tests.

- **Only as a value is returned.** Then the frames are all there is to
  keep. In the middle of evaluating there would be an expression and its
  environment too. The moment is never more than a few steps away, so the
  tick is put off by one until it comes.
- **A share goes with a turn, not with a dispatch.** `(proc/self)` and
  others like it put the process back at the front of the queue. If that
  began a new share, a loop around it could never be stopped. So a share
  begins when the process is not the one that ran last.
- **One scheduler inside another.** The outermost whose share is over is
  the one obeyed, and what it stops includes the whole of the inner one,
  its loop and all. The inner's own share is looked at again on the first
  step after that is put back. If it waited for the next tick, which is
  the end of the outer share, the outer would win every time and the inner
  process would never be stopped.
- **I/O is looked at after each stop**, and not after 64 turns as
  otherwise. Processes that have to be stopped take long turns.
- **The least share is 16.** Stopping costs a step for each scheduler, so
  with a share of one or two everything could go on that.

| | |
|---|---|
| Not asked for | 0.2% to 0.3% more instructions, on `fib` and the ring benchmark |
| 4,096, on the ring benchmark | 0.3% more again |
| 4,096, twenty processes counting inside a `try` | 0.3% |
| A 5 ms sleep beside three processes that never stop | wakes about 0.3 ms late |

### The Slight half

The loop's state is its arguments:

```
(proc/loop s procs next main io)

  s       the scheduler value
  procs   dict: pid → (proc/parent joiners zombies waiting detached)
  next    the next pid to hand out
  main    () until process 1 finishes, then its result
  io      dict: ticket → (pid . k)
```

Nothing here is mutated. Each turn of the loop calls itself with new
values, and the dictionaries share structure with their predecessors.

`proc/effect` has one clause per cold effect:

| Effect | What happens |
|---|---|
| `proc/spawn` | allot a pid, add a record, `sched/spawn` the child, `sched/resume` the parent with the pid; a third item in the effect marks the child detached |
| `proc/detach` | mark a running child of the caller detached, or drop a finished one from the caller's zombies |
| `proc/exit` | the process finished; pass on its result (below) |
| `(error ...)` | the process failed; report it if nobody is joining, then as for exit |
| `proc/join` | add to the target's joiners, and note in the joiner's record whom it is joining; or collect a held result; or raise `no-process` |
| `proc/kill` | cancel any I/O ticket, take it out of the joiners of whatever it was joining, then as for exit with `(error killed pid)`; if the killer is the parent, the child is detached first, so nothing is held |
| `proc/io` | submit the request, park the process against its ticket |
| `proc/parent` | resume with the parent's pid |
| one of the above, put together wrongly | the process ends with `(error bad-effect effect)` |
| anything else | if any handler is installed outside `proc/run`, perform it again there and resume with the answer; if none is, the process ends with `(error unhandled effect)` |

**A process's mistake is its own.** The loop is ordinary Slight code
running outside every process, so an error raised in it ends `proc/run`
and every process with it. Nothing a process can put in an effect may do
that. There are three kinds of mistake, and each stays with the process
that made it:

- *A pid that is not one*, given to `proc/join`, `proc/kill` or
  `proc/detach`. The process table is a dictionary, and a string or a
  fraction is not a key: looking one up raised `not-a-key` in the loop.
  Now the loop checks first (`sched/pid?`) and answers with an error
  value, `(error (error not-a-pid value))`, which the function that
  performed the effect raises where it was called, as `proc/join` always
  has with a failed process's error. A `try` around the call catches it.
  Joining oneself gets `join-self` the same way; it used to wait for ever.
- *An effect of the scheduler's own, with the wrong shape*, such as
  `(proc/spawn)` with no function. It fits no clause, and used to be taken
  for somebody else's effect and passed outward. The Rust half had the
  same fault in a worse form: it took the items of `(proc/send)` without
  looking, and read off the end of the heap.
- *An effect nobody knows.* Passing it outward is right when a handler is
  there to receive it. When none is, performing it would end the program,
  so the loop asks first (`ctl/handled?`).

In the last two the process ends with the error, as it would for one it
raised itself: reported if nobody is joining it, raised in whoever is.

**A killed joiner is forgotten.** A process waiting in `proc/join` is in
its target's list of joiners as `(pid . continuation)`. If it was killed
while it waited, the entry used to stay until the target ended, and with
it the dead process's whole continuation: a long-lived server that
clients join and are killed waiting for held every one of them. The
joiner's record now says whom it is joining, in the field that holds an
I/O ticket when it waits for that instead (a process waits for one thing
at a time), and `proc/kill` takes it out of that list. The list is
searched to do it, so killing many joiners of one process costs by their
number each time.

**Passing on a result** (`proc/reap`): if anyone is joining, they are all
woken with it. Otherwise, if the parent is alive, it is recorded among the
parent's zombies, to be collected by a later `proc/join` or discarded when the
parent itself ends. That bounds how long a result can linger: no longer
than the process that might ask for it.

That bound is not enough for a parent that lives long and never asks: a
loop that forks a handler per request held one result per request, 860,000
cells after 100,000 children that each gave a four-item list. So a child
can be **detached**, and its result is then dropped at its end. It happens
in two ways. `(proc/detach pid)` marks a child whose pid the parent keeps,
as the browser does with its evaluations, which it may kill but never
joins. And the resolver turns a `(fork ...)` that is a form of a sequence
other than the last into a call of `proc/spawn-detached`, since nothing
holds the pid to join with. The rule goes by where the `fork` is written,
and looks no further: a `fork` that is the last form of a `do` or an `if`
is not detached, even if that form's own value is thrown away. The same
100,000 children then peak at 234 cells.
