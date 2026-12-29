# What it cost

A row when a step ends, from what the Agent tool reports. "Again" is how
often a step went back, and to which model.

| Step | Builder | Tokens | Tool uses | Minutes | Again | Wanted running | Lines of Rust and slight |
|---|---|---|---|---|---|---|---|
| 1 | Sonnet | 208,057 | 31 | 19 | no | 1 of 11 | 2,046 |
| 2 | Sonnet | 197,514 | 33 | 20 | no | 4 of 11 | 2,442 |
| 3 | Sonnet | 207,145 | 40 | 11 | no | 6 of 11 | 3,014 |
| 4 | Haiku | 212,901 | 65 | 10 | once, to Haiku | 8 of 11 | 3,457 |
| 5 | Haiku | 324,360 | 74 | 17 | no | 11 of 11 | 4,516 |
| 6 | Sonnet (review) | 178,801 | 43 | 20 | no | 11 of 11 | 4,516 |

"Tokens" is the Agent tool's own figure, which is about the size of the
builder's context when it ended. Counting every request, step 1 was 3.9
million, of which 0.5 million weren't cache reads.

Step 4 went back once: it left the symbols a program makes uncollected,
said so, and passed its tests. Sent back, the same builder fixed it.

In all: 1,328,778 as the table counts. Counting every request, 44.6 million,
of which 1.9 million weren't cache reads. The lead's own tokens aren't in
either.

## Against the first one

Median of five runs for time, peak resident memory from one, on a 4-core
cloud machine. `fib` is of 32. `ring` is actors by pings.

| Program | Time here | First | Memory here | First |
|---|---|---|---|---|
| `fib` 32 | 0.59 s | 1.73 s | 2.4 MB | 3.6 MB |
| `ring` 1,000 by 100 | 0.04 s | 0.11 s | 2.8 MB | 4.1 MB |
| `ring` 1,000 by 1,000 | 0.39 s | 1.05 s | 2.9 MB | 3.9 MB |
| `ring` 100,000 by 10 | 0.94 s | 2.98 s | 35.4 MB | 44.0 MB |

## Step 6: stepping back

The reviewer's report, shortened. The lead reran bugs 1 to 3 and the closure
loop, and they are as it says. Bug 4 wasn't rerun.

It wrote 16 programs: six of the library's tasks and ten of its own, fixed
until the first rs-slight ran them. **3 run here as written.** With the missing
names written in slight, 12 match the first; the other four need fractions from
`/`, `math/sqrt`, `apply` or files.

Missing, by how many of the programs use it: `nth`, `and`, `/` in 4; `>=`,
`sum` in 3; `or`, `str/pad-end`, `dotimes` in 2; `max`, `member?`, `num?`,
`!=`, `str/pad-start`, `math/trunc`, `math/sqrt`, `apply`, `io/slurp`,
`io/spew` in 1. A missing name shows only when reached, so under `try` its
calculator printed `error: member?` for every line and exited 0.

1. A local function that calls a later one gets the global of that name.
   The first prints 2, this one 1 (D10):
   `(defun b () 1) (defun f () (defun a () (b)) (defun b () 2) (a)) (print (f))`
2. `proc/ask` of an ended process doesn't let others run, against D26, so a
   loop that retries would starve them. The first prints `child`, `ended`:
   `(proc/run (lambda () (fork (print "child")) (try (lambda () (proc/ask 9 ())) (lambda (e) (print "ended")))))`
3. `gen/define` in a loop grows, and so does `rec/define` with new slots,
   which grows in the first too (D27):
   `(defun go (i) (gen/define 'g (inc (% i 2))) (go (inc i))) (go 0)`
4. A million processes forked and not yet run take 523 MB, and 274 in the
   first.

Shared with the first, and against the memory rule: a closure keeps every name
in scope, so `(defun go (i f) (go (inc i) (lambda () i))) (go 0 0)` grows for
ever.

Otherwise sound: other memory loops (generators, joins, asks, parsing,
symbols) stayed flat, and thousands of random handler and process programs
differed from the first only by D18, D29 and bug 2. Not tested: interactive
use, runs over two minutes, and the Rust source, barely read.

What it would do next: fix 1 and 2, then refill `wanted/` with ordinary
programs before building more.

