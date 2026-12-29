# Values

| Type | `type-of` | Notes |
|---|---|---|
| number | `num` | one type; see below |
| string | `str` | immutable, UTF-8, indexed by character |
| symbol | `sym` | compared by identity; cheap |
| boolean | `bool` | `#true` and `#false` |
| nil | `nil` | `()`, the empty list |
| pair | `cons` | lists are chains of pairs |
| function | `lambda` | a closure |
| builtin | `builtin` | a function supplied by the host |
| continuation | `continuation` | the rest of a computation |
| dictionary | `dict` | an immutable map |

Nothing can be changed in place. Every operation that seems to change a
value gives a new one.

**Numbers.** There is one number type. Whole values are exact up to about a
billion; beyond that, and for fractions, numbers are 64-bit floats.

```lisp
(/ 6 3)                 ; => 2
(/ 1 2)                 ; => 0.5
(+ 0.5 0.5)             ; => 1
(* 100000 100000)       ; => 10000000000
```

Arithmetic takes exactly two arguments: `+ - * / %`, and `max min pow`.
One-argument functions are `abs sqrt exp sin cos tan floor ceil round
trunc`. `(rand n)` gives a whole number from 0 to n-1, and `PI` is defined.

**Truth.** Only `#false` and `()` count as false. Everything else is true,
including `0` and `""`.

```lisp
(if 0 :yes :no)         ; => yes
(if () :yes :no)        ; => no
(not ())                ; => #t
```

**Equality and order.** `eq?` and `ne?` compare any two values by
structure. `== != < <= > >=` compare two numbers, two strings or two
booleans, and it is an error to mix them.

```lisp
(eq? (list 1 "a") (list 1 "a"))   ; => #t
(== "a" "a")                      ; => #t
(< "apple" "banana")              ; => #t
```

Predicates: `nil? atom? list? cons? sym? str? num? bool? lambda? builtin?
callable? continuation? true? false?`, and `literal?` for numbers, strings
and booleans.
