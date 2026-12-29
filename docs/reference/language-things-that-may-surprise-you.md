# Things that may surprise you

- **Arithmetic takes two arguments.** `(+ 1 2 3)` is an error; write
  `(+ 1 (+ 2 3))` or `(sum (list 1 2 3))`.
- **Process, string, dictionary and I/O functions have no short names.**
  It is `proc/send` and `str/len`, never `send` or `len`.
- **A name cannot be used before the form that binds it.** A function
  captures the names that exist when it is made, and nothing is added to
  them afterwards, so `(let g (lambda () y))` followed by `(let y 1)` can
  never work. It is refused when the code is loaded: `y is bound later in
  this body; code before it cannot see it`. If a global called `y` has a
  value at that moment, the global is what is meant and nothing is
  refused.
- **A `let` between two local functions separates them.** Local functions
  written one after another can call each other. With another form
  between them, the earlier ones cannot see the later ones.
- **A `let` in a top-level `do` is a global**, as one at top level is.
  Under anything else, a `when` or a function, it is local.
- **`(proc/self)` inside `fork` is the child.**
- **Process and I/O calls need `proc/run`.** `(io/sleep 100)` at top level is an
  unhandled effect.
- **`0` and `""` are true.** Only `#false` and `()` are false.
- **A bare name in a pattern always binds.** `(match x (limit ...))` fits
  anything and calls it `limit`. To compare with a variable write
  `^limit`.
- **`match` raises when nothing fits; `recv` drops the message and takes
  the next.**
- **A child nobody joins is held.** Its result stays with its parent
  until the parent ends, unless the `fork` was written where its value is
  thrown away, or the child was detached.
- **`proc/recv` takes whatever comes next.** After a request, read the
  reply at an address: `proc/ask` does.
- **A quoted list is not evaluated inside.** `'(1 (+ 1 1))` contains the
  list `(+ 1 1)`, not `2`. Use `list` when parts must be computed.
- **A handler that swallows every effect breaks processes inside it.** It
  would intercept `proc/send` and `proc/recv` as well. Pass on what you do not
  handle, as `try` does.
