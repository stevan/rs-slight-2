# What this is not

It is the part of CLOS that fits a language with no mutation.

- **A record is never changed.** `rec/with` gives another. There is no
  `setf`, and so nothing for an initializer or a `:before` method on one
  to do. Something with state and identity is a process.
- **One parent.** A class inherits from at most one other.
- **No method combination** but calling the next method, and no
  metaobject protocol.
