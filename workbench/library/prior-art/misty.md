# Misty

- about: actors, capabilities, messages, memory
- read: October 2026, for a64-slight
- source: Douglas Crockford; <https://mistysystem.com>, <https://github.com/douglascrockford/Misty>
- used by: nobody yet; a64-slight noted its ideas and took none

A capability-secure, distributed actor language. When it was read it was a
specification, a tokenizer and a parser, with no runtime.

**Like a64-slight underneath.** A turn handles one message and ends with an
empty stack. Each actor has a heap of its own, collected by copying, so one
actor pauses and not the world. Messages are copied. An address is a
capability. A bug ends one actor.

**Unlike it above.** It has mutable records and arrays, callbacks rather
than a receive, DEC64 as its only number, and null where a64-slight stops.

**Ideas worth another look**

- Hold a turn's sends until it ends, and drop them if it fails.
- `couple`, a one-way link between actors.
- Powers granted when a program is built, with narrower versions to hand
  on.
- The requestor combinators, from Crockford's Parseq and Pronto:
  `sequence`, `parallel`, `race`, `fallback`, `time_limit`.
- Readable patterns in place of regular expressions.
