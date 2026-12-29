# Every process call is an effect

The functions a program calls are one line each in `lib/Process.slight`:

```
(defun proc/send  (pid msg) (perform (list :proc/send pid msg)))
(defun proc/recv  ()        (perform '(proc/recv)))
(defun proc/yield ()        (perform '(proc/yield)))
(defun proc/spawn (thunk)   (perform (list :proc/spawn thunk)))
...
```

A process does not know what a scheduler is. It performs, and whatever
handler is beneath it decides what that means.
