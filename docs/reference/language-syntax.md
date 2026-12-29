# Syntax

```lisp
42  -7  3.14            ; numbers
"text\n"                ; a string; \n \t \r \e \" \\ are understood
name  list?  proc/send  ; symbols: any run of characters without spaces or ( ) ' " ;
#true  #false           ; booleans (also #t and #f)
()                      ; the empty list, also called nil
(f a b)                 ; a list; evaluated, it is a call
'x                      ; the same as (quote x)
:x                      ; also (quote x): a symbol used as a name for itself
'(:x :y)                ; inside a quote it is just the symbol: the list (x y)
; from a semicolon to the end of the line is a comment
```

Evaluating a list calls its first element with the rest as arguments, unless
the first element is one of the special forms described below.

```lisp
(+ 1 2)                 ; => 3
'(+ 1 2)                ; => (+ 1 2)
:red                    ; => red
(list :a "b" 3)         ; => (a "b" 3)
```
