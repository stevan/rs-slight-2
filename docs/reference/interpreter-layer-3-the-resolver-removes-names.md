# Layer 3: the resolver removes names

The reader produces ordinary data. Before any of it runs, the resolver
rewrites it into code:

- A local variable becomes `VAR(n)`: skip n environment cells.
- Any other name becomes `GLOBAL(i)`: a slot in the global table.
- A special form becomes a list headed by an opcode.

There are eight opcodes: `QUOTE`, `IF`, `LAMBDA`, `DO`, `LET`, `DEFINE`,
`MATCH`, `IN`.
Everything else in the language is rewritten into those:

| Written | Becomes |
|---|---|
| `(when c body ...)` | `(IF c (DO body ...) ())` |
| `(cond (test body ...) ...)` | nested `IF`s |
| `(case x (v body ...) ...)` | `LET` the subject, then `IF`s on `(eq? subject v)` |
| `(and a b)`, `(or a b)` | `LET a`, then `IF` on it |
| `(fork body ...)` | `(proc/spawn (LAMBDA ...))` |
| `(match x (pattern body ...) ...)` | `LET` the subject, then a `MATCH` for each clause |
| `(recv (pattern body ...) ...)` | that, on `(proc/recv)`, inside a `LAMBDA` that calls itself to take the next message after one nothing fits |
| `(defun- ...)`, `(define- ...)` | as `defun` and `define`; the name is noted as private |
| `(alias new old)` | no code: `new` is made to resolve to `old`'s slot |
| `(defun f ...)` inside a body | `LET` of a named `LAMBDA` |
| `(defun f ...) (defun g ...)` inside a body | `(LET F (LET (IN 1 G) ...))`, and `g` inside `f` is `(IN depth G)`: see below |
| `(let x v)`, `(define x v)` at top level | `(DEFINE slot v)` |
| `(do a (let x v) b c)` | `(DO a (LET v (DO b c)))` |

The last row is the important one. `let` is not an assignment: it wraps the
rest of the sequence, which is evaluated in an environment one cell longer.
`define` inside a body is the same word, and `let` at top level is
`define`.

**Local functions that call each other.** An environment is never added
to, so a function cannot capture one defined after it. Local functions
written one after another get round that without it. All of them close
over one environment, E: the one where the first is defined. Inside `f`,
then, `g` is simply "the closure of `g`'s `LAMBDA` over E", and E is the
tail of whatever environment `f`'s code is running in, a known number of
cells down. The resolver writes a reference to `g` there as
`(IN depth G)`, where `G` is the `LAMBDA` node itself and `depth` is how
many names have been bound since the group began: `f`'s own slot, its
parameters, and anything bound inside it down to the reference. The
machine drops that many cells from the environment and makes the closure.
Each reference makes a new closure, one cell, which is equal in every way
that can be observed to the one bound to `g` after the group.

After the group each function is an ordinary variable. The first is bound
to its `LAMBDA`, evaluated in E. The second is bound with E one cell down
by then, so its value is `(IN 1 G)`, the third's `(IN 2 H)`. A function
refers to itself through its self slot, as any named lambda does, and one
local function on its own is compiled exactly as before.

The nodes are allocated first, with empty bodies, so that every body can
hold the others' nodes; each body is written into its node when it has
been resolved. That is the one place code is written after it is
allocated, and it is finished before any of it can run.

**Names bound later.** While a body is resolved, the names its `let`,
`define` and local `defun` forms bind are kept. A name that is not a local
where it is used, is one of those, and is not a global with a value at
that moment, is an error: it could only become a global lookup that fails
when the code runs. A global that has a value is taken to be what was
meant, since `(let count (count xs))` after a use of `count` is ordinary
code.

No names exist at run time. A variable reference is a count, a global is an
index, and a closure's environment holds only values.

Code is allocated as permanent cells: the collector neither frees nor scans
it. Permanent cells come from blocks appended to the heap, so code gets
ever-increasing indices in the order it is produced. The debug tables rely
on that.

Quoted data and literals are copied into permanent cells with the code.
One kind of value cannot be: a dictionary, a function, a continuation or
an address that a program put into data and gave to `code/eval`. The code
refers to the value itself, in the ordinary heap, where the collector
would never find the reference. So the machine keeps a set of such cells
and marks from it at every collection. They are kept for as long as the
code is, which is for good. Before this the value was freed and the code
went on pointing at its cell, which soon held something else.
