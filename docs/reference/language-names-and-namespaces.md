# Names and namespaces

Every global has a namespace: the part of its name before the slash.
`str/len` is in `str`, `list/map` in `list`, `proc/send` in `proc`. This is
a naming convention and nothing more; there is no import and no module.

| Namespace | What is in it |
|---|---|
| `math/` | arithmetic and numeric functions |
| `cmp/` | comparison and equality |
| `type/` | `type/of` and the type predicates |
| `list/` | pairs and lists |
| `str/` | strings |
| `dict/` | dictionaries |
| `io/` | printing, time, files |
| `err/` | errors |
| `ctl/` | effects and control |
| `code/` | reading and evaluating code |
| `proc/` | processes |
| `sys/` | the running system |
| `test/` | the test library |
| `tty/` | the terminal |

Writing `(list/map math/inc (list/list 1 2 3))` would be tiresome, so the
standard library gives the most used names a short form:

```lisp
(map inc (list 1 2 3))                    ; => (2 3 4)
(list/map math/inc (list/list 1 2 3))     ; => (2 3 4)
```

There are short names for arithmetic and comparison, the type predicates,
the pair and list functions, and `concat`, `print`, `pprint`, `handle`,
`perform`, `resume`, `apply`, `try`, `raise` and `error?`. The string,
dictionary, process and I/O functions are always written in full. This
guide uses the short names where they exist.

**Aliases.** A short name is made with `alias`, at top level:

```lisp
(defun shape/area (w h) (* w h))
(alias area shape/area)
(area 3 4)                                ; => 12
```

An alias is another name for the same global, not a copy. Redefine the
original and the alias follows:

```lisp
(defun shape/area (w h) (* w h))
(alias area shape/area)
(defun shape/area (w h) :redefined)
(area 3 4)                                ; => redefined
```

Defining something under a name that is an alias takes the name back. The
original is untouched, and code that used the short name before the
definition keeps meaning what it meant then.

```lisp
(defun take (n) (list :my-own-take n))
(take 3)                                  ; => (my-own-take 3)
(list/take 1 (list :a :b))                ; => (a)
```

**Private names.** `defun-` and `define-` work exactly as `defun` and
`define`, and record the name as private: part of how a library works, not
something to call from outside. Nothing enforces it. Tools such as the
browser mark private names.

```lisp
(defun- shape/check (n) (if (< n 0) (raise :negative) n))
(defun shape/square (n) (* (shape/check n) (shape/check n)))
(shape/square 4)                          ; => 16
(sys/private? :shape/check)               ; => #t
```

**Documentation.** The comment directly above a definition is its
documentation. A blank line between them breaks the connection.

```lisp
;; (shape/double n) is twice n.
(defun shape/double (n) (* 2 n))
(sys/doc :shape/double)                   ; => "(shape/double n) is twice n."
```
