# Lists

```lisp
(cons 1 (list 2 3))                  ; => (1 2 3)
(car (list 1 2 3))                   ; => 1
(cdr (list 1 2 3))                   ; => (2 3)
(cadr (list 1 2 3))                  ; => 2
```

`head` and `tail` are other names for `car` and `cdr`. There are also
`cddr` and `caddr`.

The standard library, written in Slight (`lib/Prelude.slight`):

```lisp
(map inc (list 1 2 3))                           ; => (2 3 4)
(filter (lambda (x) (> x 1)) (list 1 2 3))       ; => (2 3)
(remove (lambda (x) (> x 1)) (list 1 2 3))       ; => (1)
(foldl 0 + (list 1 2 3))                        ; => 6
(foldr () cons (list 1 2 3))                    ; => (1 2 3)
(length (list :a :b))                            ; => 2
(reverse (list 1 2 3))                           ; => (3 2 1)
(append (list 1 2) (list 3))                     ; => (1 2 3)
(take 2 (list 1 2 3))                            ; => (1 2)
(skip 2 (list 1 2 3))                            ; => (3)
(nth 1 (list :a :b :c))                          ; => b
(find (lambda (x) (> x 1)) (list 1 2 3))         ; => 2
(member? 2 (list 1 2 3))                         ; => #t
(range 1 5 1)                                    ; => (1 2 3 4 5)
(sum (list 1 2 3))                               ; => 6
```

`filter` keeps what its function says yes to and `remove` drops it; `grep`
is another name for `filter`. `map`, `filter` and `remove` call their
function on the items in order. `foldl` calls
`(f acc x)` from the left and runs in constant space; `foldr` calls
`(f x acc)` from the right.

`(dotimes start end f)` calls `(f i)` for each `i` from `start` up to but
not including `end`.

Association lists, for small tables:

```lisp
(define table (assoc :b 2 (assoc :a 1 ())))
(lookup :b table)                    ; => 2
(lookup :z table)                    ; => not-found
```
