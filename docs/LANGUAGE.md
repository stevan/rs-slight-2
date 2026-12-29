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
`defun`, `when`, `cond`. At top level a name is a global. In a body it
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

## Builtins

- Arithmetic, on two numbers: `+ - * %`. `inc` and `dec`.
- Comparing two numbers, strings or booleans: `< <= > ==`. `eq?` compares
  anything by structure. `not`, `nil?`.
- Lists: `cons car cdr cadr caddr list append length reverse map filter
  range take skip`, `(list/foldl start f items)` and `list/sum`. The list
  functions are also `list/map` and so on. `(range from to step)` ends on
  `to`, or on the first number past it.
- Text: `concat` (or `str/concat`) joins any values as text;
  `(str/join sep items)`.
- Output: `(print a b ...)` writes text and a newline; `(pprint x)` writes
  a value as a program would.
- `@ARGV` is the list of the program's arguments.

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

## Errors

A mistake ends the program with `FILE: unhandled: (error kind detail)`.
Nothing can catch one yet.
