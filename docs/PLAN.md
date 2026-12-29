# Plan

The language works and its tests pass at the end of every step. Each step
is one sub-agent's work, sized so that few of them have to read in.

## Where the steps stand

| Step | What | State |
|---|---|---|
| 1 | The core | next |
| 2 | Handlers and `match` | outlined |
| 3 | Processes | outlined |
| 4 | Text, dictionaries and standard input | outlined |
| 5 | Records and generic functions | outlined |
| 6 | Step back | outlined |

A state is **built**, **begun**, **proposed**, **next** or **outlined**.

"Read" lists pages of `docs/reference/`, each without its `.md`. Every
builder has read `CLAUDE.md`. Builtins are named as the wanted programs
call them; a short name is an alias of the long one (`map`, `list/map`).

### 1. The core

Builder: Sonnet. Gets running: `sieve`, and the benchmark `fib`.

Read: `language-syntax`, `language-values`, `language-definitions-and-bindings`,
`language-functions`, `interpreter-the-picture`, `interpreter-layer-1-a-value-is-one-word`,
`interpreter-layer-2-the-heap-is-one-array-of-cells`,
`interpreter-layer-3-the-resolver-removes-names`, `interpreter-layer-4-the-machine`,
`interpreter-layer-6-memory-management`; and the traps `deep-nesting`,
`size-arithmetic` and `growing-memory`.

- The reader, the resolver, the machine with its frames on the heap, the
  collector, the printer, and the driver (D5, D6, D7).
- Forms: `quote`, `if`, `lambda`, `do`, `let`, `define`, `defun`, `when`,
  `cond`.
- `+ - * % < <= > ==`, `inc`, `dec`, `not`, `nil?`, `eq?`, `cons`, `car`,
  `cdr`, `cadr`, `caddr`, `list`, `append`, `length`, `reverse`, `map`,
  `filter`, `list/foldl`, `list/sum`, `range`, `take`, `skip`, `print`,
  `pprint`, `str/join`, `str/concat`, `concat`, and `@ARGV`. Those that can
  be are written in slight, in `lib/Prelude.slight`.
- Frames must be able to be cut into segments, since step 2 needs it.
- Tests 010 on: numbers and where they become floats, closures, tail calls
  a million deep, recursion 100,000 deep, lists nested 100,000 deep read,
  printed and compared, and each builtin at its edges.
- One Rust test: a loop of a thousand turns and one of a million end with
  the same size of heap.

### 2. Handlers and `match`

Builder: Sonnet. Gets running: `exceptions`, `generators`, `scheduler`.

Read: `interpreter-layer-5-control`, `language-errors`,
`language-effects-and-continuations`, `language-conditionals`.

- `handle`, `perform`, `resume`, `try`, `raise`; the machine's own errors
  performed as effects; `match` as an operation of the machine's; `case`.
- Tests 200 on: a handler inside a handler, an error repaired by resuming,
  a continuation resumed twice, patterns of each kind.

### 3. Processes

Builder: Sonnet. Gets running: `ping-pong`, `ring`.

Read: `language-processes` as far as "A share of steps", and
`scheduler-the-picture`, `scheduler-two-ideas-it-rests-on`,
`scheduler-one-message-step-by-step`, `scheduler-who-owns-what`,
`scheduler-why-it-is-split-this-way`.

- `proc/run`, `proc/self`, `proc/send`, `proc/recv`, `proc/join`,
  `proc/detach`, `fork`, `recv`, `ctl/dotimes`. The run queue and the
  mailboxes are in Rust from the start: the first one began in slight, and
  moving them made the ring ten times faster.
- Tests 300 on: a process that fails, joined and not; one that ends with
  messages unread; a deadlock.
- One Rust test: a process that forks and forgets a hundred thousand
  others doesn't grow.

### 4. Text, dictionaries and standard input

Builder: Haiku. Gets running: `word-count`, `transfers`.

Read: `language-strings`, `language-dictionaries`, `language-input-and-output`.

- `str/len`, `str/sub`, `str/split`, `str/lc`, `str/index-of`,
  `str/to-sym`, `str/format-num`; `dict/get`, `dict/put`, `dict/has?`,
  `dict/keys`, `dict/with`; `io/read-line`, which may stop every process
  while it waits; and `code/parse`.
- Tests 400 on: each at its edges, with text past ASCII, which strings
  count by character.

### 5. Records and generic functions

Builder: Haiku. Gets running: `shapes`, `expr`, `account`.

Read: `language-records-and-generic-functions`, `records-the-picture`,
`records-layer-1-a-record-is-a-cell-and-a-list`,
`records-layer-2-classes-by-version-and-by-name`,
`records-layer-3-a-generic-function-is-called-like-any-function`,
`records-the-next-method`, `records-the-three-forms`,
`records-records-in-match`, and in `language-processes` only "Asking, and
addresses".

- `defrecord`, `defgeneric`, `defmethod`, `next-method`, `rec/get`,
  `rec/with`, `rec/ancestors`, `type/class`, records in `match`;
  `proc/ask`, `proc/reply`; `math/PI`, `math/round`.
- Tests 500 on: a method chosen by two arguments, one that no class fits,
  the next method when there is none.

### 6. Step back

Builder: none. A fresh Sonnet agent does the review in
`workbench/method/PROCESS.md`, "Stepping back", writing its ten programs
from the library's tasks and its own, and changes nothing. The lead puts
what it says at the end of `COSTS.md`.

## Bends

None: the wanted programs are the first rs-slight's own.

## Parked

Cases that no wanted program meets: a line each, with the program.
