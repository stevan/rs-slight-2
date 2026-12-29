# Layer 3: a generic function is called like any function

A generic function is a value of its own kind: an immediate word holding
a number, as a builtin and a scheduler are. The machine already had two
things that can be called and are not closures, and gathers their
arguments into a list. A generic function is a third.

```
(shape/area c)

  the callee is a generic function, so its arguments are gathered
  classes of the first n arguments ──▶ the same as the last call's?  yes ─┐
                                        in the cache?                yes ─┤
                                        find and order the methods ───────┤
                                                                          ▼
                              call the first method with (the-rest . arguments)
```

All of it happens inside the step that makes the call, so a call of a
generic function is the same number of machine steps as a call of an
ordinary function with the same arguments. That is asserted in the tests.
Counted in instructions, one turn of a loop that makes one such call is
about 2% more than the same loop calling a plain function.

**Why not find the method in Slight?** The scheduler is split in two
because an effect handled in Slight costs about 110 machine steps and one
handled in Rust about 3. The same would be true here, and a generic
function is called far more often than a process is spawned. With one
parent there is also very little to compute: see below.

**The cache** is keyed by the versions of the classes of the arguments
chosen by, and holds the applicable methods as a list, most specific
first. It is emptied when a method is added. A new version of a class
has a new number, which is simply not in it yet. It has one entry for
each combination of classes the function has been called with, however
many calls there are.

**Choosing.** A method applies if each of its classes is the argument's
own or one of its ancestors. Its distance for that argument is how far
along the chain its class is. Methods are ordered by distance for the
first argument; where two are for the same class there, by the second;
and so on. This is the CLOS rule. With chains it cannot tie, because two
methods at the same distance for every argument are for the same classes,
and those are one method: adding the second replaced the first. So there
is no ambiguity to report.

A generic function chooses by its first n arguments, from 1 to 4, and n
is fixed when it is defined. It may take more arguments than it chooses
by.
