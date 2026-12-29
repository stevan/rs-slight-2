# The picture

```
   your processes        (proc/send p msg)  (proc/recv)  (proc/join p)  (io/sleep 100) ...
          │ perform
          ▼
   ┌──────────────────────────────────────────────────────────────┐
   │ src/sched.rs  (Rust)      run queue, mailboxes               │
   │   handles: send  recv  yield  self          ── hot, every msg│
   └──────────────────────────────────────────────────────────────┘
          │ anything else, as the value (pid effect k)
          ▼
   ┌──────────────────────────────────────────────────────────────┐
   │ lib/Process.slight        process table, I/O tickets         │
   │   handles: spawn exit join kill io error    ── cold, rare    │
   └──────────────────────────────────────────────────────────────┘
          │
          ▼
   the machine:  handle / perform / resume
```
