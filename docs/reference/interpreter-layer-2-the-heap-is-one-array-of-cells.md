# Layer 2: the heap is one array of cells

A cell is two words, with one byte of metadata in a parallel array holding
its kind and two collector bits. A pair costs nine bytes.

Everything is built from cells:

| Kind | First word | Second word |
|---|---|---|
| pair | first | rest |
| closure | code | captured environment |
| continuation | frames | handler |
| float | low half | high half |
| string | offset in the text arena | length in bytes |
| dictionary node | value | children |
| address | slot in its scheduler's table | the scheduler's serial |
| record | the version of its class | its values, a list |
| frame | a field | the next cell of the frame |

An environment is a chain of pairs, and so is code.

One size of cell means allocation is popping a free list and there is no
fragmentation, ever. Things that need more than two fields, such as frames,
are short chains of cells.

Two things sit beside the cell array.

**The text arena.** Strings are the one variable-size value. Their bytes
live in a separate buffer; each entry is a four-byte header (the index of
the owning cell) followed by UTF-8. A string cell is the only thing that
points at its bytes, so the collector can slide live text to the front of
the arena and fix up exactly one cell per string.

**The global table.** A plain array of words, indexed by slot number. It is
the only thing a program can overwrite.
