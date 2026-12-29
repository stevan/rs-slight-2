# Left out, and what each would take

- **Methods in the source tables.** A name has one definition as far as
  `sys/source`, `sys/edit-source`, `sys/users` and the browser know, and
  a generic function has one for each method. At present a class and a
  generic function have their definition and its comment like anything
  else, and a method, added by a call, has none: the browser says which
  classes a generic function has methods for, and cannot show or edit
  them. This is the larger piece of work.
- **Checking a method against its generic function when it is read.**
  A method with the wrong number of parameters is found when it is
  added (`wrong-number-of-classes`), or, if the two differ only beyond
  the parameters chosen by, when it is called.
- **A method for one particular value**, as CLOS's `eql`. The cache would
  need to be keyed by values, and `match` inside a method does it.
- **A function to print a record with.** The printer is Rust and cannot
  call Slight and carry on. Records are written as their values; anything
  else is a function to call.
