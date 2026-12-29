# Layer 5: control

`k` is the current segment. `m` holds the segments beneath it.

```
 m:  (handler2 . k2) → (handler1 . k1) → ()
 k:  the frames running now
```

| | What it does |
|---|---|
| `(handle thunk handler)` | push `(handler . k)` onto `m`; start `thunk` with an empty `k` |
| `(perform payload)` | pop `m`; wrap the current `k` in a continuation cell; switch to the saved `k`; call the handler with `(payload continuation)` |
| `(resume c value)` | push `(handler . k)` onto `m` using the continuation's handler; switch to its frames; return `value` into them |
| a segment ends | pop `m`; return the value into the saved `k` |

Each is a handful of pointer moves, whatever the depth of the stack.

Three properties:

- **One-shot.** `resume` clears the continuation's frames, so a second
  resume fails. This is what gives every frame a single owner.
- **Deep.** A continuation remembers its handler, and resuming reinstalls
  it.
- **Nearest handler.** `perform` always goes to the top of `m`. There are
  no effect tags; a handler that wants only some payloads performs the rest
  again to pass them outward.

One thing detaches more than a segment: the scheduler stopping a process
that is inside handlers of its own. See
[scheduler-design.md](scheduler-design.md#stopping-a-process-inside-handlers).

Errors use the same route. When the machine detects one, it builds
`(error kind detail)` and performs it. If `m` is empty the run ends with a
trace; otherwise the nearest handler receives it like any other payload,
and may even resume with a replacement value.

Exceptions, generators and processes are all library code on these three
operations.
