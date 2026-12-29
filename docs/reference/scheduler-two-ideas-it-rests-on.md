# Two ideas it rests on

**A process is a segment.** The machine has a frame chain `k`, which is the
code running now, and a meta-stack `m` of suspended chains beneath it, each
paired with a handler. A parked process is its frame chain wrapped in a
continuation cell. Nothing else about a process exists in the machine: no
thread, no stack, no process object.

**A handler is anything callable.** `perform` pops the top of `m`, wraps
the current `k` in a continuation cell, switches to the chain beneath, and
calls the handler with `(payload continuation)`. Nothing requires the
handler to be Slight code.

A scheduler value, printed as `#<scheduler 0>`, is callable. That is how
the Rust half gets in.
