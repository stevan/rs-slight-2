# Errors

An error is a list: `(error kind detail)`. The machine raises them for
mistakes such as calling something that is not a function.

`(try thunk on-error)` runs `thunk`. If an error is raised inside it,
`on-error` is called with the error, and its value is the result.

```lisp
(try (lambda () (car 5)) (lambda (e) e))          ; => (error not-a-pair 5)
(try (lambda () (+ 1 2)) (lambda (e) :failed))    ; => 3
(try (lambda () (raise :my-reason)) caddr)        ; => my-reason
```

`(raise x)` raises `(error raised x)`. `(error? x)` tests whether a value
is an error list.

Kinds the machine raises include `unbound`, `not-callable`, `arity`,
`not-a-pair`, `not-a-number`, `not-a-string`, `not-comparable`, `syntax`,
`io` and `dead-continuation`. The list functions raise `not-a-list` for
something that is not one, and `take` and `skip` raise `list-too-short`
with how many items were missing. A `match` that nothing fits raises
`no-match`.

```lisp
(try (lambda () (map inc 5)) (lambda (e) e))        ; => (error not-a-list 5)
(try (lambda () (take 3 '(1))) (lambda (e) e))      ; => (error list-too-short 2)
```

An error that nothing catches ends the program with a stack trace; see
[When something goes wrong](#when-something-goes-wrong).
