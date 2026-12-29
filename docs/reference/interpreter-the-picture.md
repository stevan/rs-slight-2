# The picture

```
 text ──reader──▶ data ──resolver──▶ code ──machine──▶ value
                                              │
            ┌─────────────────────────────────┴────────────┐
            │ registers:  c  e  k  m                       │
            └──────┬───────────────────────────────────────┘
                   │ every reference is a cell index
   ┌───────────────▼──────────────┐   ┌──────────────┐  ┌─────────────┐
   │ cell heap: 2 words + 1 byte  │   │ text arena   │  │ global table│
   │ pairs, envs, closures,       │   │ string bytes │  │ the mutable │
   │ frames, code, floats, dicts  │   │              │  │ root        │
   └──────────────────────────────┘   └──────────────┘  └─────────────┘
```

| File | What it holds |
|---|---|
| `src/word.rs` | the tagged 32-bit value |
| `src/heap.rs` | cells, the free list, the text arena, the collector |
| `src/reader.rs` | text to data |
| `src/resolver.rs` | data to code |
| `src/machine.rs` | the evaluator and the control primitives |
| `src/builtins.rs` | primitives |
| `src/debug.rs` | source positions, stack traces, the profiler |
| `src/io.rs` | the completion queue |
| `src/sched.rs` | the scheduler's hot path |

The library at the repository root is all of the above and has no
dependencies. `cli/` is the `slight` command, which adds the terminal.
