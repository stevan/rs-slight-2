# Decision log

**User** means Stevan decided it; **default** means the plan took it and it
wasn't discussed, so it's fair to revisit. A number is never reused. An
entry says what was decided, why, and what was rejected.

## Scope

**D1. A second rs-slight, built with the workbench, beginning with the
programs the first one already runs.** *(User, 29 December 2026: "For
rs-slight's wanted/ programs, let's start with ones that rs-slight already
runs.")* Eleven were chosen for the plan: seven of its examples and four of
the library's. Left out: `parked`, which is broken in the first one;
`trace`, which tests stack traces; `collide`, which needs nothing `shapes`
and `expr` don't; `fib`, kept as a benchmark; and those that need a
terminal or a clock.

**D2. The first rs-slight, at its commit 54ecf43, is the oracle.**
*(Default)* It's an existing implementation of the same language, so its
answers cost nothing and are independent of this one. `make oracle` writes
a test's `.expected` from it and `make checks` holds every program to it.
What isn't promised: the words of an uncaught error's stack trace, how a
closure or a process prints, the order of `dict/keys`, and anything about
memory or speed. A program meant to differ says `; differs: Dn`. Rejected:
a referee and models, which cost a quarter of a step each in the designer
experiment and would only restate what the oracle says.

**D3. The first one's documents may be read, and its source may not.**
*(Default)* The documents are decisions, and reading them is why this can
be done cheaply. Copying the code would teach nothing about the method.

**D4. A form or builtin is in when a wanted program uses it.** *(Default)*
The first one has 392 global names and the eleven programs use 69. Those
69, by step, are in `PLAN.md`. Rejected: the whole surface, which is most
of the cost and none of the use.

## Implementation

**D5. Rust with no dependencies: a library, and `slight` as its binary.**
*(Default, as the first one.)* `slight FILE [-- ARGS]` runs a program and
prints only what the program prints. An error nobody catches is `FILE:
unhandled: PAYLOAD` on stderr and exit 1; the first one's stack trace after
it is not wanted yet.

**D6. `SLIGHT_GC_STRESS=n` collects before every nth step.** *(Default)*
Built in step 1, with the collector. `make stress` uses 64: the first one's
tests collected before every step, which was slow enough to keep programs
small.

**D7. Limits stop a program in the language's own words.** *(Default)*
Code nested more than 400 forms deep is a syntax error. Data has no limit,
so reading, printing, comparing and copying it are loops with a list of
their own. A size is checked before anything is made. (The library's traps
`deep-nesting` and `size-arithmetic`: the first rs-slight had both.)

## Project

**D8. The work is planned by a large model, led by a medium one, and built
by medium and small ones.** *(User, 29 December 2026: "use sub agents and
smaller models (as a continuation of the experiment), the aim is to do it
as cost/token efficiently as possible"; who does which is a default.)*
`briefs/lead.md` has the rules, and `COSTS.md` the account.

## The core (step 1)

**D9. The limits' numbers.** *(Default)* A heap past 2^27 cells (1.2 GB of
them) is `(error out-of-memory ())`, and a string past 2^28 bytes is
`(error too-long ())`. Endless recursion reaches the first in a few
seconds. Rejected: a setting for either, which no wanted program needs, and
a smaller heap, which would cap real data.

**D10. What no wanted program uses of the forms step 1 built.** *(Default,
from D4; kept by the user, 29 December 2026: "Keep both differences")* A local `defun` can call itself but not one written after it, and
a name used before the `let` that binds it isn't refused when loaded: both
are `(error unbound name)` when run, unless a global has that name, which is
then used without a word. (The step 6 review found that. The user approved
this knowing only of the error.) No `apply`. Rejected: the first one's
`IN` node and its check.

**D11. An atom, and a pure builtin of atoms, is run without a step or a
frame.** *(Default)* `(< n 2)` and `(- n 1)` are most of a small loop. One
that fails is evaluated again the long way, so that step 2 finds the frames
an error needs; only builtins with no effect are run early. Rejected:
a frame for every argument, as `interpreter-layer-4-the-machine` has it.

**D12. A builtin in the Prelude means the builtin.** *(Default)* The
Prelude's code holds it, not the global, so `(define + -)` leaves `inc` and
`map` alone, as in the first one. Its own helpers, `%pair?`, `%not-a-list`
and `%too-short`, are globals a program could see. Rejected: a second table of
globals for the Prelude.

**D13. The oracle's stack traces are cut off, not marked as differing.**
*(Default)* `t/checks.py` drops the lines after `unhandled:`, so an
uncaught error's test is still checked against the first one (D2, D5). It
and `t/run.sh` now pass a test's `; args:` to the program. Rejected:
`; differs: D5` and expected output written by hand.

**D14. `fib` is `examples/fib.slight`, of 25.** *(Default)* It is a test
like the others, and small enough to run under `make stress`; time a
larger number by changing it in a copy. Rejected: a directory of
benchmarks for one program.

## Handlers and `match` (step 2)

**D15. The meta-stack is cells on the heap, and running out of memory isn't
performed.** *(Default)* A function that handles itself for ever then ends
as endless recursion does (D9), and the collector needs one more root. A
handler couldn't make room, so none is asked. Rejected: a `Vec` of
segments, which grows with no limit.

**D16. `^name` is built, and `error?` isn't.** *(Default)* No wanted program
uses `^name`, but the plan asks for patterns of each kind, and without it
`^x` would silently bind a name. `try` matches `('error ..._)` itself, so
nothing needs `error?` (D4). Rejected: a syntax error for `^name`. Until
step 5, `(space/class ...)` in a pattern is an ordinary list whose first
item is bound.

## Processes (step 3)

**D17. The whole scheduler is Rust, and a parked process is not a cell.**
*(Default)* The plan puts the run queue and mailboxes there; with them,
join and detach are a few lines more, where a half in slight would want
dictionaries, which are step 4's. A process is its frames and the segments
above its scheduler's prompt, cut off and joined on without copying, and
held in the scheduler's tables, so it takes none of the two heap kinds left.
A pid is a number, and past 2^30 a float. Rejected: `Process.slight`, as the
first one has.

**D18. A process call is not an effect inside `proc/run`.** *(Default; kept by the user, 29 December 2026: "Keep both differences")* The
first one performs each, so a `handle` inside a process sees `(proc/send 2
x)`, and a payload nothing in the process handles is passed to a handler
around `proc/run`. Here the calls go straight to the scheduler, and such a
payload ends the process as `unhandled`. Outside a run they're performed, as
in the first. No wanted program looks. Rejected: decoding effects at the
prompt, and performing from below it with a continuation to resume.

**D19. What processes leave out.** *(Default, from D4)* A share of steps,
`proc/yield`, `proc/spawn` by name, `proc/parent`, `proc/kill`, monitors,
timers and joining several. `proc/run` takes one argument. `proc/ask` and
`proc/reply` are step 5's. A process that dies says `process N died:
PAYLOAD` on stdout without the first one's trace, which `t/checks.py` drops
from the oracle's output as D13 does.

## Text, dictionaries and standard input (step 4)

**D20. A dictionary is a treap in the heap.** *(Default)* `()` is the empty
dictionary, as the reference says, and a node is one heap cell of the one new
kind, `Dict`: its first word is the entry `(key . value)`, its second the
children `(left . right)`. Order is by the key's bits, and priority is a
bijection of those bits, so no two keys tie and an update rebuilds only the
path it touches. Rejected: a sorted list (linear lookup), and a HAMT (more
code than the wanted programs need). Keys are checked as integers, symbols
or booleans. `dict/keys` comes in bit order, which the reference doesn't
promise; `word-count` sorts its own output. Printed as `#<dict>`, which the
reference doesn't say.

**D21. Names a program makes while running are collected.** *(Default, from
CLAUDE.md's memory rule)* `str/to-sym` and `code/parse` make names with
`intern_dynamic`; the reader and resolver, the machine's own error names and
the builtins' names pin theirs with `intern`, and a name read from the program
after being made at runtime is pinned too. A collection marks each symbol word
it reaches (the heap's cells, the roots, arguments, and every word the
scheduler holds: queued and parked processes, mailboxes, unclaimed outcomes),
and then frees each unmarked dynamic name: it leaves the name table and the
index, and its id goes on a free list that the next new name takes. Pinned
names are never freed, so code and globals never see a reused id; nothing in
Rust keeps a runtime symbol's id across a collection, since collections happen
only between steps. Tests: `tests/limits.rs` (a million new names end with as
many names and as much heap as ten thousand) and `t/424-symbols-kept` (names
held in a dictionary, a mailbox and a parked process survive thousands of
collections). Rejected: weak references in the table (the trace already
visits every holder, so nothing more is needed), and reclaiming names only at
the end of a `proc/run` (a long loop would still grow).

**D22. `io/read-line` holds every process while it waits.** *(Default, from
the plan's step 4)* It is a plain read on standard input inside the builtin,
so no other process runs until a line comes or the input ends. The reference
says the call waits without stopping others; that needs the scheduler to park
the caller and resume it, which this step doesn't build. A line loses its `\n`
and any `\r` before it; the last line needs no end; `()` is the end.

**D23. Arity, and the errors' details.** *(Default)* `str/format-num` takes two
or three arguments and `dict/with` one or more; a builtin's arity is one
number, so both are `None` and check their own count, raising `arity` with
the builtin itself. An odd key or value in `dict/with` is `(error no-match
(x))` with the last argument, as the first one says. `code/parse` raises
`syntax` with the reader's message. Dotted pairs are not read: no wanted
program writes one.

## Records and generic functions (step 5)

**D24. A record is a cell of its own kind; a class, a generic function and an
address are immediates.** *(Default)* A record is one `Record` cell: the
number of its class's version, then its values as a list, as
`records-layer-1` has it. It is the sixteenth kind, all the 4-bit mask holds.
A class value, a generic function and an address are immediates with subtags
6, 7 and 8, holding a version's number, a generic's, and an address's. Rejected:
a kind for each (none would fit the mask), and a record as a dictionary with a
class in it, which the reference counts at fifteen times the memory.

**D25. Addresses are collected as symbols are (D21), and a reply to one nothing
holds is dropped.** *(Default, from CLAUDE.md's memory rule.)* `proc/ask` makes
an address in the scheduler's table, and an ask that waits holds its address
as a root. The collector frees each address nothing reaches, and its number is
given again. A reply needs the address, and a value that holds the address keeps
its number, so a late reply cannot reach another ask. A reply to an address
whose ask is over is dropped. Rejected: a counter that never repeats (a program
that asks for ever would stop after 2^26 asks), reuse at once (a late reply
could reach a new ask), a user-visible `proc/address` and `proc/read`, and
`proc/send` to an address, which no wanted program uses (D4).

**D26. `proc/ask` and `proc/reply` yield as a send does.** *(Default)* The
message is queued for the target or handed to it at once, and the asker parks,
so the target runs next. `proc/reply` gives `()` and yields as `proc/send`
does: the replier goes to the back of the queue, and the asker after it.
Rejected: a reply that doesn't yield, which would let the replier run on while
the asker's answer waits.

**D27. A class is a version of its name, and a version is kept for good. OPEN:
this breaks CLAUDE.md's memory rule.** *(Default, as `records-limits` says.)*
A definition with the same parent and slots gives the version there is; another
is a new version. Records made before keep theirs, and a pattern for a class
fits one only if its slots begin with the class's. The forms `defrecord` and
`defgeneric` are refused inside a function, but the functions under them,
`rec/define` and `gen/define`, aren't, and a loop can call them. `rec/define`
with new slots on every turn grows here as in the first one (292 MB after a
million, and 13 s where the first takes 1.6). `gen/define` of one name with two
arities in turn grows here (86 MB after a million) and not in the first (13).
Rejected for now: freeing versions nothing holds, which needs them renumbered,
since records name them by number.

**D28. Dispatch, and the errors the forms raise.** *(Default.)* Of the methods
that apply, the order is CLOS's: nearer for the first argument, then the
second, and so on. A generic function chooses by one to four arguments
(`generic-arity` otherwise). A method for a class not yet defined is
`not-a-class`. A method with as many classes as its generic function has
parameters is required: otherwise `wrong-number-of-classes`, which the
reference names. A call that no method fits is `(no-method (name class ...))`,
and `next-method` with no next is `(no-next-method ())`, as the first one
names them. Defining a generic function again with the same arity keeps its
methods; with another arity it starts over. The other errors are ours:
`not-a-class`, `not-a-record`, `no-slot`, `not-a-symbol`, `not-a-generic`,
`duplicate-slot`, `not-an-address`, `ended`. A rest parameter in `defgeneric` or
`defmethod` is a syntax error: no wanted program has one (D4).

**D29. What a class, a generic function and an address print as.** *(Default;
the reference doesn't promise it.)* A class prints `#<class NAME>`, a generic
function `#<generic NAME>`, an address `#<address>`. A record prints as the
reference shows it. Rejected: printing a record as its slots by name, which
would need the printer to call slight (`records-left-out`).

**D30. `math/round` halves up, and `math/PI` is a constant of the Prelude.**
*(Default; the oracle checks it: `(math/round -2.5)` is `-2`.)* `math/round` is
`floor(x + 0.5)`. Rust's `round` gives `-3`, which the first one doesn't.
`math/PI` is a `define` in the Prelude, so a program may redefine it.
Rejected: a builtin that takes no arguments, where the wanted programs write
`math/PI` with none.
