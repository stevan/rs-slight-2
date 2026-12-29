# Addresses

`proc/recv` takes the oldest message. Erlang's answer to "but I am waiting
for one reply in particular" is selective receive: search the mailbox for
a match and leave the rest. The answer here is a second inbox.

```
            pid 7's mailbox  ──►  (proc/recv)       anyone may send
process 7
            address A        ──►  (proc/read A)     only 7 reads
```

**An address is a cell.** `(proc/address)` allocates a cell of kind `ADDR`
holding two raw numbers, a slot and the scheduler's serial, and makes the
entry for that slot in the scheduler's table: the owner's pid, a mailbox,
and the owner's continuation while it waits in `proc/read`. Like a
process's mailbox, the entry is mutable state beside the heap; the cell
never changes.

**The collector closes it.** Nothing in the heap points at a table entry
but the cell. So when the sweep frees an `ADDR` cell, it notes the slot,
and the machine clears the entry and puts the slot on a free list. That is
all the lifetime management there is: no call to close one, no list of
addresses per process, and no identifier that runs out, since a slot is
only given out again once no reference to it can exist. Twenty thousand
asks leave the table and the heap no larger than one does (asserted in
the tests).

What that costs: a message sent to an address nobody holds any more
stays until the next collection, since mailboxes in the table are roots.

**An owner that ends.** `sched/kill` does not look for the addresses of
the process it forgets. An entry whose owner is no longer alive is emptied
when it is next sent to, or before the next collection, whichever comes
first, so a dead process's continuation does not outlive it by more than
one collection.

**`proc/send` to an address** takes one more branch than to a pid, and only
when the target is not a number. `proc/address` and `proc/read` are handled
in Rust, like the other hot effects, so a `proc/ask` without its monitor
cost 234 machine steps where a send and a `proc/recv` to the same process
cost 131; the difference is building the message with the address on its
end and unwrapping the reply.

**A scheduler's serial** is needed because scheduler slots are used again.
An address made under one `proc/run` and used under another names a
scheduler that is gone: sending to it does nothing, and reading it is an
error.
