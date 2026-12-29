# Layer 4: the machine

Four registers:

| | |
|---|---|
| `c` | the expression being evaluated, or the value being returned |
| `e` | the environment |
| `k` | the frame chain: what to do with the value when it arrives |
| `m` | the meta-stack: suspended frame chains, each with a handler |

There are two states, and the whole evaluator is two functions.

**Eval** (`step_eval`) looks at `c`. A literal, variable or global becomes
a value at once. A special form or call pushes a frame onto `k` and
evaluates a sub-expression.

**Return** (`step_return`) pops the top frame of `k` and gives it the
value. The frame decides what happens next.

`IN` pushes no frame either: `(IN depth expr)` is `expr` in the
environment `depth` cells down, and when `expr` is a `LAMBDA`, which is
all the resolver puts there, the closure is made in the same step. A call
of a function defined beside the caller therefore costs the steps of a
call of a global, and one cell for the closure.

`MATCH` is the one operation that does more than that in a step.
`(MATCH depth pattern body otherwise)` reads the variable `depth` cells
down the environment, sets `pattern` against it, and goes on with `body`
in an environment extended by the parts the pattern names, or with
`otherwise`, which is the next clause. It pushes no frame, so both are in
tail position.

It is in the machine because of what it cost outside it. `match` was
first rewritten into `IF`s and `LET`s over `car`, `cdr` and `cons?`, then
onto helper functions that checked a list's length in one call. Each
clause tried was still several calls: a loop over a list took 54 steps an
item against 30 for one written by hand. As an operation a clause is one
step whatever its pattern, the same loop is 17 steps an item, and the
scheduler's own loop, which matches every effect, went from 911 steps for
a spawn, join and exit to 704.

A pattern for a record is stored as a cell of the kind a record is, so a
list pattern is never asked whether it might be one. See
[records-design.md](records-design.md#records-in-match).

### Frames

| Frame | Fields | On receiving a value |
|---|---|---|
| if | position, environment | evaluate one branch |
| sequence | position, environment | discard it and evaluate the next form |
| let | position, environment | cons it onto the environment and evaluate the body |
| define | global slot | store it |
| call | position, accumulator, callee, environment | see below |
| marker | position | pass it on unchanged |

The marker is not pushed by evaluation. It is left where a builtin failed,
so that the continuation given to a handler records where; see Layer 7.

A frame is a chain of cells: one per field, the last also holding the link
to the frame beneath. The machine never uses the Rust stack for a Slight
call, so recursion is limited by memory and not by a stack size.

"Position" is the code cell of the sub-expression the frame is waiting on.
The machine needs it to find what comes next, and the same cell is what a
stack trace reads.

### Environments

An environment is an immutable list of values. `VAR(n)` walks n links and
takes the first of what it finds. Nothing is ever changed in place, so:

- a closure is just a code pointer and an environment pointer;
- capturing a continuation never has to copy an environment;
- two closures made in the same scope share it safely.

### Calls

A call evaluates the callee first. If it is a closure, the accumulator
starts as the closure's captured environment, and each argument is consed
onto it as it is produced. When the last argument arrives, the accumulator
is the callee's environment.

```
(f a b)   where f is a closure over environment E

  evaluate f          accumulator = E
  evaluate a          accumulator = (a . E)
  evaluate b          accumulator = (b a . E)
  pop the frame; evaluate f's body in (b a . E)
```

There is no argument list to build and then bind, and a call allocates one
cell per argument plus its frame.

For a builtin the accumulator is a plain list of the arguments, which the
builtin consumes and frees.

### Tail calls

The call frame is popped before the callee's body is evaluated. Nothing of
the caller remains unless it pushed some other frame first, which is
exactly the case where it still has work to do.

So tail position is not something the resolver analyses. It is a fact about
the shape of `k`: a call is a tail call when no frame was pushed between it
and its caller's caller. A loop written as recursion runs in constant
space, and the test suite checks that a million iterations leave the heap
no larger than a thousand do.
