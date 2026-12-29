# Strings

Strings are indexed by character, starting at 0.

```lisp
(concat "n = " 42 ", " :sym)         ; => "n = 42, sym"
(~ "foo" "bar")                      ; => "foobar"
(str/len "héllo")                    ; => 5
(str/sub "hello" 1 3)              ; => "el"
(str/split "a,b,c" ",")              ; => ("a" "b" "c")
(str/join ", " (list "a" "b"))       ; => "a, b"
(str/index-of "hello" "l")               ; => 2
(str/starts-with "hello" "he")           ; => #t
(str/pad-start "7" 3 "0")                ; => "007"
(str/uc "abc")                           ; => "ABC"
(str/format-num 7 3 "0")                 ; => "007"
(str/repr (list 1 "two"))            ; => "(1 \"two\")"
```

- `concat` takes any number of values of any type and joins them as text.
  `~` joins exactly two strings.
- `str/repr` gives the text a value would be written as, quotes included.
- Also: `lc str/repeat str/last-index-of str/ends-with str/pad-end hex`.
- A string too long to hold, asked of `str/repeat` or the padding
  functions, is `(error too-long n)`.
- `(str/split-at s i)` gives the two halves. `(str/splice-at s i text)`
  inserts text at `i`; with `()` in place of the text it deletes the
  character before `i`.
