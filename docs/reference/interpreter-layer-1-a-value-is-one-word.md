# Layer 1: a value is one word

Every value is a 32-bit word, tagged in its low bits.

```
...............................1   small integer, 31 bits, signed
..............................00   reference: the index of a heap cell
pppppppppppppppppppppppppp ssss 10   immediate: 4-bit subtag, 26-bit payload
```

Immediates are `()`, the booleans, symbols, builtins and schedulers. Three
more appear only inside code: a local variable position, a global slot and
a special-form opcode. One is internal: `UNBOUND`, a marker that is never a
user value.

A reference is an index, not an address. That is what lets the whole heap
be one array, keeps a reference at four bytes on a 64-bit machine, and
makes the design portable to anything that can hold an array of integers.
