# Layer 8: the outside world

**Builtins** receive the machine, not just their arguments. Most compute a
value; some change the machine's state and return nothing, which is how
`handle`, `perform`, `resume`, `apply` and `code/eval` are ordinary first-class
values and not special forms.

**I/O is a completion queue.** `io/submit` starts an operation and returns
a ticket; `io/poll` returns the next finished ticket with its result.
Timers sit in a heap and are fired by the poll. File and standard-input
reads run on a small pool of worker threads, since a file cannot be polled
for readiness. Workers hand back plain Rust data, and only the interpreter
thread turns it into heap values, so the heap is never locked. Unsolicited
events such as key presses arrive on named streams in the same queue.

**Hosts extend the machine** with `Vm::add_builtin` and `vm.io.stream`. The
terminal and widgets are built that way in `cli/`; the core has no
knowledge of them. The host may also replace `Vm::out`, where `io/print`
writes; the terminal does, so that printing while the screen is open is
kept for a transcript instead of scribbling on the display.

**The scheduler's hot path** is in `src/sched.rs`, and is the one piece of
mutable state apart from the global table. See
[scheduler-design.md](scheduler-design.md).
