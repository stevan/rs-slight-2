# Smaller decisions

**Exit is an effect.** A process body is wrapped as
`(perform (list :proc/exit (thunk)))`. Every return to the Slight loop
therefore goes through the handler and has the same shape, and a process
that simply finishes needs no special case.

**Continuations the host alone has seen are freed on resume.** A
continuation made by a hot effect never reaches Slight code, so nothing
else can hold it, and its cell is freed the moment it is resumed. This is
why the hot path creates no garbage. Continuations Slight has seen, such as
a joiner's, are left to the collector.

**A scheduler is a value, not a global.** Each `proc/run` makes its own, and the
handler installed on a process is that particular scheduler. A process can
call `proc/run` itself, and the inner scheduler's queue, pids and I/O are
its own. To the outer scheduler the whole inner run is one long step of
that process: nothing else of the outer one runs until it returns.

**Scheduling order.** `proc/send` and `proc/recv` put the calling process at the back
of the queue even when it could continue, so processes that communicate
take turns. `proc/self`, `proc/spawn` and `proc/parent` let the caller continue at once.
