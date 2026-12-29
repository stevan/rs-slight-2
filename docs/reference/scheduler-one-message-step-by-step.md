# One message, step by step

**1. The Slight loop asks for work.**

```
(let event (sched/run s))
```

At this moment `k` is the loop's own continuation: "bind the result to
`event` and carry on". Call it `K_L`.

**2. `sched/run` starts a process.** It pops the run queue and does what
`resume` does:

```
m:  (s . K_L) → ...        the scheduler as handler, the loop parked below
k:  the process's frames
```

The process runs.

**3. The process calls `(proc/send p msg)`**, which performs
`(proc/send p msg)`. The machine pops `m`, so `k` is `K_L` again, and calls
the handler `s` with the payload and the process's continuation.

**4. The handler recognises a hot effect.** In Rust, with no Slight code
running:

- the sender's continuation goes to the back of the run queue;
- if `p` is waiting in `proc/recv`, it is queued with the message; otherwise the
  message goes into `p`'s mailbox;
- it calls `sched_run` again, which is step 2 for the next process.

`K_L` is not touched by any of this. It sits underneath while any number of
processes take turns.

**5. Eventually a process performs something else**, say `(proc/join p)`. The
handler does not recognise it, so it returns a value:

```
(pid (proc/join p) k)
```

A returned value goes to the current `k`, and that is `K_L`. So the Slight
loop's call to `(sched/run s)` finally returns, with that list as `event`.

**6. The Slight loop handles it** in `proc/effect`, updates its process
table, and goes round to step 1.

Seen from Slight, `sched/run` is a function that means: run processes until
something interesting happens, then say what.
