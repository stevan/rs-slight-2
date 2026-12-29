# Limits

- **Cooperative unless given a share.** Then nothing interrupts a process
  that does not perform an effect. Nothing interrupts a builtin at all.
- **No selective receive.** `proc/recv` takes the oldest message; a reply
  is read at an address instead.
- **A timer for an address nobody holds** is only dropped once the
  collector has closed the address. If nothing else is left to run, the
  program waits for such a timer to end.
- **No links.** A process can be told of another's end with a monitor,
  but nothing ends one process because another did.
- **An inner scheduler blocks the outer one** while it runs, unless the
  outer gives a share, and always while it waits for I/O: its loop waits in `sched/poll`, which stops the whole
  machine. What the outer one was waiting for is kept for it, not lost.
- **An unknown effect is contained only when nothing is outside.** With a
  handler around `proc/run`, such as a `try`, the loop cannot tell whether
  that handler knows the effect, and passes it on. If it does not, the
  effect reaches the top and ends the program, as it would from anywhere.
- **A scheduler whose loop is killed is not freed** until the top-level
  form ends: a process that called `proc/run` and was killed during it
  leaves that inner scheduler, and what it was waiting for, behind.
- **A `try` between a process and the scheduler adds a hop** to every
  `proc/send` and `proc/recv` made inside it, because it must pass them outward by
  hand.
