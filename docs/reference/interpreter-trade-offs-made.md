# Trade-offs made

- **Fixed cells over variable objects.** Simple allocation and no
  fragmentation, at the price of chaining cells for anything with more
  than two fields.
- **Indices over pointers.** Half the size on a 64-bit machine and a heap
  that can be relocated or serialised, at the price of an add on every
  access.
- **Resolved tree over bytecode.** The machine walks list structure, which
  is larger and slower than bytecode but keeps code and data the same
  shape.
- **One-shot continuations.** Frames can be freed eagerly and updated in
  place. Resuming a continuation twice is impossible; cloning one
  explicitly would be the way to add it.
- **No mutation.** No write barriers, no cycles, and safe sharing between
  processes without copying. State has to live in function arguments or in
  a process.
- **Stop-the-world, non-generational collection.** Short to write and easy
  to trust. Every collection re-marks everything live, so a program with a
  great deal of long-lived data pays for it repeatedly.
- **The resolver calls itself.** A program's own recursion is frames on
  the heap, and so is the collector's marking, but the Rust code around
  the machine runs on the stack of whatever thread it is given. Anything
  there that called itself once for each list inside a list could be run
  off the end of that stack by data nested deeply enough, which a program
  can build in a loop, or read from text: the reader, the printer,
  equality and the copying of quoted data all did, and ended the program.
  Each is now a loop with a list of what remains to be done. The resolver
  itself is too large to turn inside out, and has a limit instead: code
  nested more than 400 forms deep (64 in a debug build, where every call
  takes ten times the room) is refused as a syntax error. Data has no
  limit.
- **Permanent code.** The collector skips it entirely, but anything made by
  `code/eval`, `code/load` or `code/reload` is never reclaimed, and neither
  is a dictionary or function that data given to `code/eval` held. Each edit
  accepted in the browser leaves the old definition's code behind.
