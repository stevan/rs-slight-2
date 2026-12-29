# Dictionaries

A dictionary maps keys to values. Keys are integers, symbols or booleans.
The empty dictionary is `()`, and every update gives a new dictionary that
shares almost all of its structure with the old one.
`(dict/with d key value ...)` changes several keys at once.

```lisp
(define d (dict/put (dict/put () :a 1) :b 2))
(dict/get d :a :none)                ; => 1
(dict/get d :z :none)                ; => none
(dict/has? d :b)                     ; => #t
(dict/keys (dict/del d :a))          ; => (b)
(dict/get d :a :none)                ; => 1
```

The last line shows that `dict/del` did not change `d`.

Use a dictionary when a table is large or keyed by number; an association
list is simpler for a handful of entries.
