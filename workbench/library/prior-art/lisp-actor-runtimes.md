# Actor runtimes in the Lisp family

- about: actors, processes, scheduling, memory, benchmarks
- read: 11 November 2026, for a64-slight
- source: each project's repository, manual and changelog, listed in <https://github.com/stevan/a64-slight/blob/main/docs/research/actor-runtimes-lisp.md>
- used by: a64-slight's benchmarks (its D293), which gained Gambit, Racket and Swish

A survey of fourteen: Gambit and Termite, Gerbil, Racket, Swish, Chez,
Guile Fibers, CHICKEN, Loko, Cyclone, LFE, Clojerl, Clojure's core.async,
SBCL with Sento, and Janet. For each it has how processes are scheduled,
what memory they share, how a message travels, and whether the project was
alive that month.

**The main findings**

- Isolated heaps with copied messages exist only on the BEAM and in
  Racket's places, and a place is a whole VM. Every Scheme's lightweight
  processes share one heap and pass messages by reference.
- A waiting Gambit thread is a continuation on the heap, about 1,850 bytes.
- A parked core.async `go` block is a closure and an array of state, about
  1,520 bytes, with no stack at all.
- Handing a message back and forth across cores is dear. core.async took
  twice its one-core time and SBCL five times.

The timings are from one noisy cloud machine and place the runtimes only
roughly. Versions and activity date quickly: check before quoting.
