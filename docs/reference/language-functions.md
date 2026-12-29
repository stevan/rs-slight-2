# Functions

```lisp
(lambda (x) (* x x))                 ; an anonymous function
((lambda (x) (* x x)) 5)             ; => 25

(defun adder (n) (lambda (x) (+ x n)))
((adder 3) 4)                        ; => 7
```

A function body is a sequence, so it can contain `let`s and several forms.

**Rest parameters.** A final parameter written `...name` receives any
further arguments as a list.

```lisp
(defun tag (name ...items) (list name (length items) items))
(tag :a 1 2 3)                       ; => (a 3 (1 2 3))
(tag :b)                             ; => (b 0 ())
```

**Local functions.** A `defun` inside a body makes a function that exists
only there. It can call itself, and it sees the names bound before it.

```lisp
(defun count-down (n)
    (defun go (i acc) (if (> i n) acc (go (inc i) (cons i acc))))
    (go 1 ()))
(count-down 4)                       ; => (4 3 2 1)
```

Local functions written one after another, with nothing between them, are
a group: each can use every other, whichever comes first, to call it or to
hand it to something.

```lisp
(defun parity (n)
    (defun even? (n) (if (== n 0) :even (odd? (dec n))))
    (defun odd? (n) (if (== n 0) :odd (even? (dec n))))
    (even? n))
(parity 7)                           ; => odd

(defun squares (xs)
    (defun all (xs) (map square xs))
    (defun square (x) (* x x))
    (all xs))
(squares (list 1 2 3))               ; => (1 4 9)
```

Any other form between two local functions ends the group. Those after it
see those before it, as they see any name bound before them, but not the
other way round:

```lisp
(defun report (n)
    (defun double (x) (* 2 x))
    (let limit (double n))
    (defun clip (x) (if (> x limit) limit (double x)))
    (list (clip 1) (clip n)))
(report 3)                           ; => (2 6)

(try (lambda ()
        (code/eval '(defun broken ()
                        (defun first () (second))
                        (let between 1)
                        (defun second () between)
                        (first))))
     caddr)   ; => "second is bound later in this body; code before it cannot see it"
```

An anonymous function can also be given a name for calling itself:

```lisp
((lambda fact (n) (if (== n 0) 1 (* n (fact (dec n))))) 5)   ; => 120
```

**Loops are recursion.** There is no loop construct. A function that calls
itself as its last act runs in constant space, however many times round.

```lisp
(defun sum-to (n acc) (if (== n 0) acc (sum-to (dec n) (+ acc n))))
(sum-to 100000 0)                    ; => 5000050000
```

Recursion that is not in tail position is limited only by memory, not by a
stack size.

`(apply f args)` calls a function with a list of arguments.

```lisp
(apply + (list 1 2))                 ; => 3
```
