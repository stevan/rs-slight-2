# slight

The language as it is, for someone writing programs in it. It changes in
the same commit as the feature, and says only what's built. A program is a
block marked `slight` with a block marked `output` straight after it, and
`make checks` runs each one.

`slight FILE [-- ARGS]` runs a program.

## Values

Numbers, strings, symbols (`'name`, or `:name`), `#t` and `#f` (also
`#true`, `#false`), the empty list `()`, pairs and functions. Only `#f` and
`()` count as false. Whole numbers are exact up to about a billion; beyond
that, and for fractions, they're 64-bit floats. Nothing can be changed.

## Forms

`quote` (`'x`), `if`, `lambda`, `do`, `let` and `define` (the same word),
`defun`, `when`, `cond`, `case`, `match`. At top level a name is a global. In a body it
lasts for the rest of that sequence. A call that is a function's last act
takes no space, so loops are recursion.

```slight
(defun count-down (n)
    (defun go (i acc) (if (< n i) acc (go (inc i) (cons i acc))))
    (go 1 ()))
(define add (lambda (x ...more) (list/sum (cons x more))))
(print (count-down 4) " " (add 1 2 3))
(print "half " 0.5 ", big " (* 100000 100000))
```

```output
(4 3 2 1) 6
half 0.5, big 10000000000
```

## `case` and `match`

`(case x (value body ...) ...)` takes the first clause whose value is `eq?`
to `x`; a clause that starts `#true` is the default.

`(match x (pattern body ...) ...)` takes the first clause whose pattern
fits. `_` fits anything, a name fits and binds it, a number, string,
boolean, `()` or quoted datum (`:tag`, `'(1 2)`) is compared whole,
`^name` is what that variable holds outside the match, and `(p1 p2)` is a
list of just that many, `(p1 ...rest)` of at least that many. If none fits
it's the error `no-match`.

```slight
(defun total (items)
    (match items
        (()                      0)
        (((:add n) ...others)    (+ n (total others)))
        ((_ ...others)           (total others))))
(define stop :end)
(print (total '((add 2) (skip) (add 3))))
(print (map (lambda (x) (case x (0 "none") (#true "some"))) '(0 4)))
(pprint (match 'end (^stop :done) (_ :more)))
```

```output
5
("none" "some")
done
```

## Handlers

- `(handle thunk handler)` runs `thunk`. If it performs, `handler` is
  called with the payload and the continuation, and its value is the value
  of the `handle`.
- `(perform payload)` calls the nearest handler.
- `(resume k value)` carries on from the `perform`, with the handler still
  installed. A continuation can be resumed once.

```slight
(defun count-from (n) (perform n) (count-from (inc n)))
(defun next (event) (resume (cadr event) ()))
(define first (handle (lambda () (count-from 10)) list))
(print (car first) " " (car (next first)))
(print (handle (lambda () (+ 1 (perform :how-many)))
               (lambda (question k) (resume k 41))))
```

```output
10 11
42
```

## Processes

A process is a thread with a mailbox. Processes share nothing, and state is
a loop's arguments. These work inside `proc/run`; outside one they're
performed, as `(proc/self)`, for a handler to take.

- `(proc/run thunk)` runs `thunk` as process 1, and gives its value once
  nothing can run. If process 1 is waiting then, it's the error `deadlock`.
- `(fork body ...)` starts a process running the body, and gives its pid.
  `(proc/self)` is your own.
- `(proc/send pid message)` never waits. `(proc/recv)` takes the oldest
  message, waiting for one. Both let the others run first, as does
  `proc/join`; a process that calls none of them isn't interrupted.
- `(recv (pattern body ...) ...)` is `match` on the next message, except
  that one nothing fits is dropped, and printed by `proc/dead-letter`,
  which a program may define.
- `(proc/join pid)` waits for a process and gives its value, or raises its
  error. Once it's over only its parent can, and only once.
- A `fork` that isn't the last form of a body is detached: nothing keeps its
  result. `(proc/detach pid)` does the same by hand.
- A process that fails ends alone, and says so if nobody is joining it.
- A handler doesn't see these calls inside `proc/run`, and a payload that
  nothing in the process handles is the error `unhandled`.

```slight
(defun counter (n)
    (recv
        ((:add m)   (counter (+ n m)))
        ((:get to)  (proc/send to n) (counter n))
        (:stop      n)))

(print (proc/run (lambda ()
    (let me (proc/self))
    (let c (fork (counter 0)))
    (proc/send c '(add 5))
    (proc/send c (list :get me))
    (let seen (proc/recv))
    (proc/send c :stop)
    (list seen (proc/join c)))))
(proc/run (lambda ()
    (let broken (fork (car 5)))
    (print (try (lambda () (proc/join broken)) cadr))))
```

```output
(5 5)
not-a-pair
```

`(ctl/dotimes from to f)` calls `f` with each number from `from` up to, and
not with, `to`.

## Builtins

- Arithmetic, on two numbers: `+ - * %`. `inc` and `dec`.
- Comparing two numbers, strings or booleans: `< <= > ==`. `eq?` compares
  anything by structure. `not`, `nil?`.
- Lists: `cons car cdr cadr caddr list append length reverse map filter
  range take skip`, `(list/foldl start f items)` and `list/sum`. The list
  functions are also `list/map` and so on. `(range from to step)` ends on
  `to`, or on the first number past it.
- Text: `concat` (or `str/concat`) joins any values as text;
  `(str/join sep items)`. `str/len`, `str/sub` (from, to; clamped),
  `str/split`, `str/index-of` (-1 if absent), `str/lc`, `str/to-sym`,
  `(str/format-num n width [pad])`. Characters, not bytes, count.
- Dictionaries: `()` is empty. `(dict/put d k v)`, `(dict/get d k default)`,
  `(dict/has? d k)`, `(dict/keys d)`, `(dict/with d k v ...)`. Keys are
  integers, symbols or booleans.
- Standard input: `(io/read-line)` is the next line without its end, or `()`
  at the end. It holds every process while it waits.
- `(code/parse text)` reads the first form in `text` as data, unevaluated.
- Output: `(print a b ...)` writes text and a newline; `(pprint x)` writes
  a value as a program would.
- `@ARGV` is the list of the program's arguments, those that read as
  numbers being numbers.

```slight
(define primes (list 2 3 5 7 11))
(print (str/join ", " (map (lambda (p) (* p p)) (take 3 primes))))
(print (list/foldl 0 + (filter (lambda (p) (> p 4)) primes)))
(pprint (list "a" 'b (skip 3 primes)))
```

```output
4, 9, 25
23
("a" b (7 11))
```

```slight
(define d (dict/with () :a 1 :b 2))
(print (dict/get d :a 0) " " (dict/get d :z 0) " " (str/format-num (str/len "héllo") 3 "0"))
```

```output
1 0 005
```

## Errors

An error is a list, `(error kind detail)`, performed like any payload, so
a handler gets it and may resume with a value in place of what failed.
(For a call that can't begin, because it isn't a function or is given the
wrong number of arguments, that value is used as the function.)
`(raise x)` is the error `(error raised x)`. `(try thunk on-error)` gives
`(on-error error)` if an error is performed in `thunk`, and lets other
payloads pass.

```slight
(pprint (try (lambda () (car 5)) (lambda (e) e)))
(print (try (lambda () (raise "no")) caddr))
(print (handle (lambda () (+ 1 (car 5))) (lambda (e k) (resume k 41))))
```

```output
(error not-a-pair 5)
no
42
```

A payload nothing handles ends the program with `FILE: unhandled: PAYLOAD`.
Running out of memory ends it too, and can't be caught.
