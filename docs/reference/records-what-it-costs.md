# What it costs

| | |
|---|---|
| A record of five slots | 6 cells (54 bytes); the same in a dictionary, 91 |
| `rec/with` on the first of five slots | 2 cells |
| A call of a generic function | the machine steps of a plain call |
| `rec/get` | the machine steps of any builtin; one link followed for each slot before it |
| A cache entry | one list cell for each applicable method, and a table entry |
| Every other call | about 1% more instructions, measured on `fib` and the ring benchmark: there are two more kinds of thing that can be called |

That last figure moved by 2% either way with changes that should not have
mattered, such as the order of two tests, so it is what the compiler made
of this arrangement and not a law.
