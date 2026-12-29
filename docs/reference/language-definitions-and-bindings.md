# Definitions and bindings

`let` and `define` are the same word: `(let name value)` gives a value a
name. `defun` does it for a function. Where the form is written decides
how long the name lasts.

**At top level** the name is a global. A global can be redefined, and
functions find each other through the global table, so order of definition
does not matter. The form's own value is the name.

```lisp
(define greeting "hello")
(let times 3)
(defun shout (s) (concat (str/uc s) "!"))
(shout greeting)        ; => "HELLO!"
times                   ; => 3
(let times 4)           ; => times
```

**Inside a body** the name lasts for the rest of the sequence the form is
in: the rest of a function body, a `do`, or a clause. Nothing outside can
see it.

```lisp
(defun area (w h)
    (let a (* w h))
    (define label (concat w " by " h))
    (list label a))
(area 3 4)              ; => ("3 by 4" 12)
```

A later binding of the same name hides the earlier one; it does not change
it. A function made in between still has the earlier one.

```lisp
(defun both ()
    (let x 1)
    (let f (lambda () x))
    (let x 2)
    (list x (f)))
(both)                  ; => (2 1)
```

A name can only be used after the form that binds it. Code that uses one
before, when no global has that name, is refused when it is loaded:

```lisp
(try (lambda ()
        (code/eval '(defun early ()
                        (let show (lambda () size))
                        (let size 1)
                        (show))))
     caddr)   ; => "size is bound later in this body; code before it cannot see it"
```

`show` is made before `size` has a value, and nothing is ever added to
what a function captured, so it could not work. Put the `let` first.

`do` runs forms in order and gives the value of the last. A `do` at top
level is still top level: a `let` in it makes a global. The body of
anything else there, a `when` for one, is a body, and a `let` in it ends
with it.

```lisp
(do (let width 80) (let height 24))
(when (> width 40) (let wide #true) wide)        ; => #t
(list width height)                              ; => (80 24)
(try (lambda () wide) cadr)                      ; => unbound
```
