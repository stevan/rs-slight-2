# Conditionals

```lisp
(if (> 3 2) :bigger :smaller)        ; => bigger
(if #false :never)                   ; => ()

(when (> 3 2) :first :second)        ; => second

(defun sign (n)
    (cond
        ((< n 0)  :negative)
        ((== n 0) :zero)
        (#true    :positive)))
(sign -5)                            ; => negative

(defun describe (x)
    (case x
        (:a     "the symbol a")
        (1      "the number one")
        ("s"    "the string s")
        (#true  "something else")))
(describe "s")                       ; => "the string s"
(describe 99)                        ; => "something else"
```

- `when` is an `if` with no else and a body of several forms.
- `cond` tries each test in turn. A final `#true` clause is the default.
- `case` compares its subject with each clause's value using `eq?`.
- `and` and `or` stop early and give the value that decided them.

```lisp
(and 1 2 3)                          ; => 3
(and 1 #false 3)                     ; => #f
(or #false () 7)                     ; => 7
```

### Matching

`match` chooses a clause by the shape of a value, and names the parts.

```lisp
(defun area (shape)
    (match shape
        ((:circle r)        (* 3 (* r r)))
        ((:rect w h)        (* w h))
        ((:square side)     (* side side))
        (_                  0)))
(area '(rect 3 4))                   ; => 12
(area '(circle 2))                   ; => 12
(area "nonsense")                    ; => 0
```

The clauses are tried in order, and the first whose pattern fits is taken.
A pattern is one of:

| Pattern | Fits |
|---|---|
| `_` | anything, and binds nothing |
| `name` | anything, and binds it to `name` |
| `5`, `"text"`, `#true`, `()` | that value |
| `:tag`, `'name`, `'(1 2)` | that quoted data, compared whole with `eq?` |
| `^name` | whatever the variable `name` holds, compared with `eq?` |
| `(p1 p2 ...)` | a list of exactly that many items, each fitting its pattern |
| `(p1 p2 ...rest)` | a list of at least that many; `rest` is bound to what is left |
| `(space/class p1 p2 ...)` | a record of that class, each slot fitting its pattern: see [Records](#records-and-generic-functions) |

```lisp
(defun sum (numbers)
    (match numbers
        (()              0)
        ((n ...others)   (+ n (sum others)))))
(sum '(1 2 3 4))                     ; => 10

(match '(move (3 4) fast)
    ((:move (x y) _)  (list x y)))   ; => (3 4)

(match '(1 2 3)
    ((a b)       :two)
    ((a b c)     :three))            ; => three
```

- Patterns nest to any depth.
- A name is bound for its own clause's body and nowhere else. It can be
  bound once in a pattern; to ask that two parts be equal, bind both and
  compare them in the body.
- A bare name always binds. To compare with the value of a variable,
  write `^name`:

  ```lisp
  (defun price (item table)
      (match table
          (()                      :unknown)
          (((^item cost) ..._)     cost)
          ((_ ...rest)             (price item rest))))
  (price :tea '((coffee 3) (tea 2)))    ; => 2
  (price :milk '((coffee 3) (tea 2)))   ; => unknown
  ```

  `^name` means what `name` would mean as an expression at that place: a
  local variable or a global, from outside the match. A pattern cannot
  both bind a name and ask for it, and a variable that does not exist is
  the error `(error unbound name)` when the clause is tried.
- If no clause fits, the error `(error no-match value)` is raised. End
  with a `_` clause to make that impossible.
- There are no guards. Match the shape, and test the rest in the body.
  `^name` covers the commonest test, equality with something already
  known.
- A clause's body is in tail position, so a function that loops through
  `match` runs in constant space.
- It costs less than the same thing written by hand. A clause is tried
  in one machine step, whatever its pattern: a match on `(:add amount)`
  is 3 steps where `case` on the `car` with `cadr` for the amount is 22,
  and a loop over a list is 17 steps an item where one written with
  `car` and `cdr` is 30.

A process's loop reads well as a match on its next message:

```lisp
(defun counter (n)
    (match (proc/recv)
        ((:add amount)  (counter (+ n amount)))
        ((:get to)      (proc/reply to n) (counter n))
        (:stop          n)))

(proc/run (lambda ()
    (let c (fork (counter 0)))
    (proc/send c '(add 5))
    (proc/send c '(add 10))
    (let seen (proc/ask c '(get)))
    (proc/send c :stop)
    (list seen (proc/join c))))
; => (15 15)
```

A message that fits no clause ends such a process with `no-match`. A
final `(_ (counter n))` clause ignores what it does not understand.
`recv`, under Processes, is a match on the next message that does that
for you.
