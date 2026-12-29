# Effects and continuations

`try` is not built in. It is written with three primitives, and so are
generators and processes.

| Call | Meaning |
|---|---|
| `(handle thunk handler)` | run `thunk`; if it performs, call `handler` |
| `(perform payload)` | stop here and call the nearest handler with `(payload k)` |
| `(resume k value)` | carry on from where `perform` was called, giving it `value` |

`k` is a continuation: everything the thunk still had left to do.

```lisp
;; The handler answers the question and the body carries on.
(handle (lambda () (+ 1 (perform :how-many)))
        (lambda (payload k) (resume k 41)))       ; => 42

;; The handler declines to resume: the rest of the body is abandoned.
(handle (lambda () (+ 1 (perform :how-many)))
        (lambda (payload k) (list :gave-up payload)))   ; => (gave-up how-many)
```

Things to know:

- **The handler's value is the value of the `handle` call.** If the thunk
  finishes without performing, `handle` gives the thunk's value.
- **A continuation can be resumed once.** A second `resume` raises
  `dead-continuation`.
- **The handler stays installed** when a continuation is resumed, so the
  body can perform again and reach the same handler.
- **`perform` reaches the nearest handler.** A handler that only wants some
  payloads passes the others outward by performing them again and resuming
  with the answer. `try` does exactly this for anything that is not an
  error:

```
(defun try (thunk on-error)
    (handle thunk
        (lambda (eff k)
            (if (error? eff)
                (on-error eff)
                (resume k (perform eff))))))
```

### A generator

Because the handler's value becomes the value of `handle` and of `resume`,
the builtin `list` makes a useful handler: it turns a `perform` into the
plain data `(payload k)`.

```lisp
(defun numbers-from (n)
    (perform (list :yield n))
    (numbers-from (inc n)))

;; Run a generator until its next yield: gives ((proc/yield n) k).
(defun start (thunk) (handle thunk list))
(defun next  (event) (resume (cadr event) ()))
(defun value (event) (cadr (car event)))

(defun first-n (n event)
    (if (== n 0) ()
        (cons (value event) (first-n (dec n) (next event)))))

(first-n 5 (start (lambda () (numbers-from 10))))   ; => (10 11 12 13 14)
```

The generator is infinite; the consumer simply stops asking.
