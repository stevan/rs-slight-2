# Processes

A process is an independent thread of execution with a mailbox. Processes
share nothing and communicate by sending each other messages.

| Call | Meaning |
|---|---|
| `(proc/run thunk)` | run `thunk` as process 1 with everything it starts; gives its value |
| `(proc/run thunk share)` | the same, stopping any process that takes more than `share` steps in one turn |
| `(proc/spawn thunk)` | start a process; gives its pid |
| `(fork body ...)` | the same, for a body written in place |
| `(proc/self)`, `(proc/parent)` | this process's pid, and its parent's |
| `(proc/send pid msg)` | put a message in a mailbox; never waits; gives `msg` |
| `(proc/recv)` | take the next message, waiting if there is none |
| `(recv (pattern body ...) ...)` | take the next message and match it; one that fits nothing is dropped |
| `(proc/yield)` | let the other runnable processes go first |
| `(proc/join pid)` | wait for a process to finish; gives its value |
| `(proc/join-race pids)` | wait for the first of several to end; gives `(pid result)` |
| `(proc/join-any pids)` | the value of the first of several to finish without failing |
| `(proc/join-all pids)` | the values of all of them, once all have finished |
| `(proc/kill pid)` | end a process; a process may kill itself, and a parent that kills its child keeps no result for it |
| `(proc/detach pid)` | say that nobody will join a child; gives its pid |
| `(proc/address)` | a new inbox that only the caller reads |
| `(proc/read address)` | take the next message sent to an address, waiting if there is none |
| `(proc/after ms to msg)` | send `msg` to a pid or an address after `ms` milliseconds; gives a timer |
| `(proc/cancel timer)` | take a timer back; `#true` if it had not fired |
| `(proc/monitor pid [to])` | have `(exit pid result)` sent when a process ends; gives a monitor |
| `(proc/demonitor monitor)` | stop a monitor; `#true` if it had not told yet |
| `(proc/ask pid msg)` | send `msg` with an address to answer at, and wait for the answer |
| `(proc/ask-within ms pid msg)` | the same, giving up after `ms` milliseconds |
| `(proc/reply to value)` | answer an ask |

Process calls only work inside `proc/run`. Top-level code is not a process.

```lisp
(proc/run (lambda ()
    (let child (fork (+ 1 2)))
    (proc/join child)))                   ; => 3
```

**State lives in the loop.** Since nothing can be changed in place, a
process that needs state keeps it in the arguments of a function that calls
itself. Sending it a message is how you ask it to change.

```lisp
(defun counter (n)
    (let msg (proc/recv))
    (case (car msg)
        (:add  (counter (+ n (cadr msg))))
        (:get  (proc/send (cadr msg) n) (counter n))
        (:stop n)))

(proc/run (lambda ()
    (let c (fork (counter 0)))
    (proc/send c (list :add 5))
    (proc/send c (list :add 10))
    (proc/send c (list :get (proc/self)))
    (let seen (proc/recv))
    (proc/send c (list :stop))
    (list seen (proc/join c))))           ; => (15 15)
```

**Take care with `(proc/self)` inside `fork`.** The body of a `fork` runs in the
new process, so `(proc/self)` there is the child. Bind the parent's pid first,
or use `(proc/parent)`.

```lisp
(proc/run (lambda ()
    (let me (proc/self))
    (let child (fork (proc/send me (list :from (proc/self)))))
    (proc/recv)))                         ; => (from 2)
```

How processes behave:

- **Scheduling is cooperative.** A process runs until it calls `proc/send`,
  `proc/recv`, `proc/yield`, `proc/join`, or an I/O function. A process that loops without
  doing any of these stops everything else, unless `proc/run` is given a
  share: see [A share of steps](#a-share-of-steps).
- **Messages arrive in order** from any one sender. `proc/recv` takes the oldest
  message; there is no way to pick one out of the middle.
- **Sending to a process that has finished** is not an error; the message
  is dropped.
- **An uncaught error ends the process.** Whoever joins it has the same
  error raised, so `try` around a `proc/join` catches a child's failure. If
  nobody is joining, the process prints its error and stack trace.
- **A result is held until joined.** A finished process's value goes to its
  joiners. If there are none yet, its parent holds it until the parent
  joins or itself finishes. Only a parent can join a process after it has
  ended, and only once.
- **Unless nobody can ask for it.** A parent that starts many children and
  never joins them would hold every result for as long as it lives. So a
  `fork` whose value is thrown away, because it is a form of a body other
  than the last, starts a detached child: its result is dropped when it
  ends. `(proc/detach pid)` does the same for a child whose pid is kept,
  to send to or to kill. A detached child can still be joined while it
  runs; afterwards joining it raises `(error no-process pid)`.
- **`proc/run` ends when nothing can run.** Processes still waiting in `proc/recv`
  are discarded if process 1 has finished. If process 1 is itself stuck,
  `proc/run` raises `(error deadlock pids)`.
- **A mistake ends the process that made it, and no other.** Something
  that is not a pid, given to `proc/join`, `proc/kill` or `proc/detach`,
  is `(error not-a-pid value)` where it was given, and a `try` there
  catches it. So is joining oneself, `(error join-self pid)`. A process
  that performs an effect nothing handles ends with
  `(error unhandled effect)`, unless a handler is installed around
  `proc/run`: then the effect is passed out to it.
- **A process may call `proc/run`.** The inner run has its own processes,
  pids and timers, and while it runs nothing else of the outer one does,
  unless the outer one was given a share.

```lisp
(proc/run (lambda ()
    (let child (fork (car 5)))
    (try (lambda () (proc/join child)) (lambda (e) (list :child-failed (cadr e))))))
; => (child-failed not-a-pair)
```

```lisp
(proc/run (lambda ()
    (let odd (fork (perform (list :no-such-effect))))
    (list (try (lambda () (proc/join "nobody")) cdr)
          (try (lambda () (proc/join odd)) cdr))))
; => ((not-a-pid "nobody") (unhandled (no-such-effect)))
```

```lisp
(proc/run (lambda ()
    (let me (proc/self))
    (fork (proc/send me :working) :unwanted)     ; detached: nothing is kept
    (let kept (fork :wanted))
    (let dropped (proc/detach (fork :unwanted)))
    (list (proc/recv)
          (proc/join kept)
          (try (lambda () (proc/join dropped)) cadr))))
; => (working wanted no-process)
```

### A share of steps

A number after the thunk is how many machine steps a process may take
before the others have a turn. One that has taken them is stopped,
wherever it is, put at the back of the queue, and later carries on as if
nothing had happened.

```lisp
(defun forever () (forever))
(proc/run (lambda ()
    (let stuck (fork (forever)))
    (io/sleep 5)
    (proc/kill stuck)
    :stopped) 4096)                   ; => stopped
```

- **It is off unless asked for.** Without a share that program never ends.
- **4,096 is a good share.** It costs a busy program about a third of a
  percent. A smaller one gives quicker turns and costs more.
- **A process cannot tell.** No handler hears of it, and as nothing can be
  changed there is nothing for another process to disturb. What can differ
  is the order in which messages from different processes arrive.
- **Do not count on turns.** Without a share, everything between two
  effects happens before anyone else moves, and a program can come to lean
  on that. With one it does not. Wait for a message or a `proc/join`, and
  not for a `proc/yield` to have been long enough.
- **The screen is the exception**, being shared and changed in place. Leave
  drawing to one process.
- **One call of a builtin is one step**, however long it takes.
- A share under 16 is taken as 16. Anything but a whole number above nought
  is `(error not-a-share value)`.

### Receiving by pattern

`(recv (pattern body ...) ...)` takes the next message and matches it, as
`(match (proc/recv) ...)` would, with one difference: a message that fits
no pattern is dropped, and the next one is taken. So a process written
with `recv` is not ended by a message it does not understand.

```lisp
(defun counter (n)
    (recv
        ((:add amount)  (counter (+ n amount)))
        ((:get to)      (proc/reply to n) (counter n))
        (:stop          n)))

(proc/run (lambda ()
    (let c (fork (counter 0)))
    (proc/send c '(add 5))
    (proc/send c '(add 10))
    (let seen (proc/ask c '(get)))
    (proc/send c :stop)
    (list seen (proc/join c))))
; => (15 15)
```

- A dropped message is passed to `(proc/dead-letter message)` first,
  which prints `process 2 dropped a message nothing fits: ...`. Define
  `proc/dead-letter` again to do something else with them.
- When the last pattern fits anything, as `_` or a bare name does,
  nothing can be dropped, and `recv` is exactly a `match` on
  `(proc/recv)`.
- `recv` gives the value of the clause it took, can be written anywhere
  an expression can, and its clause bodies are in tail position.
- It reads the process's own mailbox. For an address, write
  `(match (proc/read address) ...)`.

### Asking, and addresses

`proc/recv` takes the oldest message, whatever it is. A process that sends
a request and then calls `proc/recv` for the answer may be handed something
else that arrived first. An **address** is the way round that: a second
inbox, which only the process that made it reads.

```lisp
(proc/run (lambda ()
    (let me (proc/self))
    (let a  (proc/address))
    (proc/send me :to-my-pid)
    (proc/send a  :to-my-address)
    (list (proc/read a) (proc/recv) (type-of a))))
; => (to-my-address to-my-pid address)
```

- `proc/send` takes an address wherever it takes a pid, so an address can
  go in a message for another process to answer at.
- `proc/read` takes only what was sent to that address, in order, and
  `proc/recv` never takes it.
- Only the process that made an address can read it. `proc/read` of
  anything else is `(error not-an-address value)`, and ends the caller.
- What is sent to an address whose process has ended is dropped.
- There is nothing to close. When no value refers to an address any more
  it is gone, with whatever was still waiting there.

`proc/ask` is the usual way to use one. It adds a new address to the end
of a message, sends it, and reads the answer there; the other process
answers with `proc/reply`.

```lisp
(defun counter (n)
    (let msg (proc/recv))
    (case (car msg)
        (:add (counter (+ n (cadr msg))))
        (:get (proc/reply (cadr msg) n) (counter n))))

(proc/run (lambda ()
    (let c (proc/detach (fork (counter 0))))
    (proc/send c (list :add 5))
    (proc/send (proc/self) :something-else)
    (list (proc/ask c (list :get)) (proc/recv))))
; => (5 something-else)
```

If the process ends before it answers, or had ended already, `proc/ask`
raises `(error ended pid)`. If it lives and never answers, `proc/ask`
waits for ever; `(proc/ask-within ms pid msg)` raises `(error timeout pid)`
instead once `ms` milliseconds have passed.

```lisp
(defun deaf () (proc/recv) (deaf))

(proc/run (lambda ()
    (let d (proc/detach (fork (deaf))))
    (try (lambda () (proc/ask-within 5 d (list :hello))) (lambda (e) e))))
; => (error timeout 2)
```

### Monitors

`(proc/monitor pid)` asks to be told when a process ends. The caller does
not wait. When the process ends, `(exit pid result)` arrives in the
caller's mailbox, where `result` is `(ok value)` if it finished and
`(error payload)` if it failed or was killed.

```lisp
(proc/run (lambda ()
    (let worker (proc/detach (fork (proc/recv) :finished)))
    (proc/monitor worker)
    (proc/send worker :go)
    (proc/recv)))
; => (exit 2 (ok finished))
```

`(proc/monitor pid to)` sends the notice to another pid, or to an address,
which is how `proc/ask` hears that the process it asked has gone:

```lisp
(proc/run (lambda ()
    (let worker (fork (proc/recv) (car 5)))
    (let a (proc/address))
    (proc/monitor worker a)
    (proc/send worker :go)
    (let told (proc/read a))
    (list told (try (lambda () (proc/join worker)) cadr))))
; => ((exit 2 (error (error not-a-pair 5))) not-a-pair)
```

How a monitor differs from `proc/join`:

- It does not wait, and it raises nothing: a failure arrives as data.
- It takes nothing. The result stays where it was for whoever joins, as
  the example shows, and a child that is only ever monitored should be
  detached.
- Any process can monitor any other, as often as it likes. Each monitor
  tells once.
- A process that fails still prints its error and stack trace if nobody
  is joining it, monitored or not. A monitor is told; it has not caught
  anything.

`proc/monitor` gives a monitor, a number, and `(proc/demonitor monitor)`
stops it, giving `#false` if it had told already. Monitoring a process
that has ended sends `(exit pid (error (error no-process pid)))` at once,
whatever its result was, and gives `0`. A monitor whose own process has
ended, or whose address is gone, is forgotten.

### Joining several

`proc/join` waits for one process. Three functions wait for several at
once, each taking a list of pids. They are JavaScript's `Promise.race`,
`Promise.any` and `Promise.all`.

```lisp
(proc/run (lambda ()
    (let slow (fork (proc/recv) :slow))
    (let fast (fork :fast))
    (let won  (proc/join-race (list slow fast)))
    (proc/send slow :go)
    (list won (proc/join slow))))
; => ((3 (ok fast)) slow)
```

- `(proc/join-race pids)` waits for the first to end, and gives
  `(pid result)`: which it was, and `(ok value)` or `(error payload)`.
  It raises nothing for a process that failed, since the caller needs to
  know which one it was. If some have ended already, it is the first of
  those in the list.
- `(proc/join-any pids)` gives the value of the first to finish without
  failing. If every one fails, it raises `(error all-failed payloads)`,
  the payloads in the order of `pids`.
- `(proc/join-all pids)` gives the values in the order of `pids` once all
  have finished. If one fails, its error is raised at once, as
  `proc/join` would raise it, without waiting for the rest.
  `(map proc/join pids)` is the one that waits for every process.

```lisp
(proc/run (lambda ()
    (let stuck (proc/detach (fork (proc/recv))))
    (list (proc/join-all (list (fork (proc/yield) 1) (fork 2)))
          (proc/join-any (list (fork (car 5)) stuck (fork :good)))
          (try (lambda () (proc/join-all (list stuck (fork (car 7))))) (lambda (e) e)))))
; => ((1 2) good (error not-a-pair 7))
```

What they share:

- **They join.** The result of each process they report is taken, as
  `proc/join` takes it, so joining it again raises `no-process`. And a
  process that fails while one of them waits for it does not print its
  error, since the error is going to the caller.
- **The rest are left running**, and are still the caller's: join, kill
  or detach them. A child that is left to finish, and never joined or
  detached, has its result held by its parent. Killing one that has
  already finished does nothing, so it does not let that result go;
  detaching does.
- **Any process can be waited for**, not only a child, as long as it is
  still running when the wait begins.
- An empty list is an error for `join-race`, which would wait for ever,
  gives `()` from `join-all`, and raises from `join-any`. A list with the
  caller in it raises `(error join-self pid)`.

A time limit on any process is a race against a timer:

```lisp
(defun within (ms pid)
    (let timer (fork (io/sleep ms)))
    (let won   (proc/join-race (list pid timer)))
    (let lost  (if (== (car won) pid) timer pid))
    (proc/kill lost)
    (proc/detach lost)        ; in case it had just finished, and could not be killed
    (if (== (car won) pid) (cadr won) :timed-out))

(proc/run (lambda ()
    (list (within 500 (fork :quick))
          (within 5 (fork (proc/recv))))))
; => ((ok quick) timed-out)
```

### Timers

`(proc/after ms to msg)` sends `msg` to a pid or an address once `ms`
milliseconds have passed. The caller does not wait: the message arrives
later like any other. It gives a timer, a number, and `(proc/cancel timer)`
takes the timer back.

```lisp
(proc/run (lambda ()
    (let me (proc/self))
    (proc/after 2 me :second)
    (proc/after 1 me :first)
    (let never (proc/after 60000 me :never))
    (list (proc/recv) (proc/recv) (proc/cancel never) (proc/cancel never))))
; => (first second #t #f)
```

- `proc/cancel` gives `#false` for a timer that has fired. Its message has
  been sent by then, and may still be waiting to be read.
- A pending timer keeps the program running, as a sleeping process does.
  One whose process has ended is dropped, and does not.
- A timer set for a process that had already ended is never set, and the
  timer given is `0`.
- A timer outlives the process that set it. It belongs to the process it
  will send to.
- To time out a wait on the main mailbox, send yourself a message with
  `proc/after` and handle it in the loop like the rest. There is no
  `proc/recv` with a time limit.
