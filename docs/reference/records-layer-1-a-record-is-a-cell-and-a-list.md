# Layer 1: a record is a cell and a list

```
   #<shape/rect "b" 2 3>

   RECORD cell          PAIR         PAIR        PAIR
   ┌─────────┬───┐     ┌─────┬───┐  ┌───┬───┐   ┌───┬────┐
   │ version │ ●─┼────▶│ "b" │ ●─┼─▶│ 2 │ ●─┼──▶│ 3 │ () │
   └─────────┴───┘     └─────┴───┘  └───┴───┘   └───┴────┘
```

The heap has one size of cell and no arrays, so a record's values have to
be a chain. Making that chain an ordinary list, and not cells of a kind of
their own as a frame's are, means everything that already walks lists
walks records:

- the collector, with no change at all;
- equality: two records are equal if they are of the same version of a
  class and their values are equal as lists;
- the printer, which writes a record as `#<class value ...>`;
- `rec/values`, which is the second word of the cell.

A record of n slots is n + 1 cells. Reading slot i follows i links.
`rec/with` copies the values up to the last slot that differs and shares
the rest, so changing the first slot of a five-slot record costs two
cells, not six.

The same five things in a dictionary cost 91 cells where a record costs
6. A dictionary is a tree over the bits of its keys, and the paths of
five symbols through it share very little. Much of the state in this
codebase is small dictionaries with fixed keys.

**Why not a dictionary with a class in it?** That needs no change to the
interpreter, and was the first thing considered. It costs fifteen times
the memory, and nothing could tell such a record from any other
dictionary: equality, printing and dispatch would all have to look inside.
