# Input and output

`(print a b ...)` writes its arguments as text and a newline. Strings are
written without quotes. `(pprint x)` writes one value as it would be
written in a program.

Inside `proc/run`, these wait without stopping other processes:

| Call | Meaning |
|---|---|
| `(io/sleep ms)` | wait; any number that is not negative, and `(/ 1 0)` is for ever |
| `(io/slurp path)` | the contents of a file, as a string |
| `(io/spew path data)` | write a string, or a list one item per line |
| `(io/read-line)` | a line from standard input, or `()` at the end |

A failure is raised in the calling process as `(error io "message")`.

```
(proc/run (lambda ()
    (let ticker (fork (dotimes 0 3 (lambda (i) (io/sleep 100) (print "tick " i)))))
    (io/spew "/tmp/example.txt" (list "one" "two"))
    (print (io/slurp "/tmp/example.txt"))
    (print (try (lambda () (io/slurp "/no/such/file")) caddr))
    (proc/join ticker)))
```

`(io/now)` gives milliseconds since 1970 and `(io/localtime)` a UTC date string;
neither waits.
