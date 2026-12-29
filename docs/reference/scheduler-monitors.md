# Monitors

`(proc/monitor pid to)` asks that `(exit pid result)` be sent to `to` when
`pid` ends. `proc/ask` is the reason they exist: it monitors the process it
asks, to the address it will read the reply at, so a process that dies
with a request in hand wakes its asker instead of leaving it waiting.

**They are in the Rust half, and that was not the first plan.** The plan
was a field in the process record, walked by `proc/reap`. Two things
changed it.

- An effect handled in the Slight loop cost about 156 machine steps, and
  one handled in Rust about 3. An ask needs a monitor set and stopped, so
  it would have gone from 234 steps to about 550.
- A monitor in the loop holds its address, which is a value, so the
  address could never be collected while the monitor lasted. Every ask
  would then have to stop its monitor, and an asker killed in the middle
  of one would leave a monitor on the process it asked for as long as
  that process lived. Curing that needs a second table from each process
  to the monitors it is owed, kept in step with the first.

In Rust a monitor names an address by its slot and the number the address
was `made` with, not by the cell. So it does not keep the address alive,
the collector closes the address as before, and a monitor left pointing at
a closed or reused slot is recognised and dropped. Nothing has to be
stopped by hand for memory to come back, though `proc/ask` does stop its
monitor, to keep the table short between collections.

**What stayed in Slight** is everything that decides. `proc/reap` still
determines that a process has ended and with what result, and says so
with `(sched/kill s pid result)`. The Rust half only delivers the notices:
it removes the process's list from `watched`, and for each monitor still
in `monitors` builds the notice and puts it where a `proc/send` would.

**Forgetting.** Before each collection, monitors with nobody left to tell
(a process that has ended, an address that is closed or whose owner has
ended) are dropped, and the lists in `watched` lose the numbers of
monitors that are gone. That costs one check per monitor per collection.
Twenty thousand monitors set on one long-lived process and never stopped
leave fewer than a few thousand behind at any moment (asserted in the
tests).

**A monitor does not silence the report** a failing process prints when
nobody is joining it. A joiner has the error raised in it, so the error
is going somewhere; a monitor is handed it as data and may ignore it.
A supervisor that restarts its children will therefore see each failure
printed. Whether that is wanted is the owner's to say.

`proc/ask` cost 294 machine steps with its monitor. It is 275 now that the
scheduler's loop is written with `match`, which also brought an effect
handled in that loop down from about 156 steps to about 110.

**Joining several.** `proc/join-race`, `proc/join-any` and `proc/join-all`
are written in Slight on monitors and one address: monitor every process
to the address, then read notices. Three details:

- Their monitors carry a mark, and `(sched/joined? s pid)` asks whether
  one is watching a process. `proc/report` treats that as a joiner, so a
  process that fails while one of these waits for it is silent, as it is
  for `proc/join`.
- Each notice is followed by `proc/detach` of that process, which drops
  the result a parent would otherwise go on holding. That is a trip
  through the Slight loop, and most of why `proc/join-all` costs about 240
  machine steps more for each process than `proc/join` does.
- A process that ended before it was monitored is told of as
  `no-process`, because the host does not know results. Its parent may
  hold the real one, so on that notice they try `proc/join`.
