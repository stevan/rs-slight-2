# Compiling to C, or to machine code

- about: compiler targets, tail calls, garbage collection
- read: October 2026, for a64-slight (measured with clang 18)
- source: <https://github.com/stevan/a64-slight/blob/main/docs/BACKGROUND.md>, "Compiling to C instead"
- used by: a64-slight stayed with assembly; curly and this workbench's calculator emit C

**For C**

- One backend for every machine the C compiler knows.
- Better code for little work. `fib`'s recursive path came to 33
  instructions from clang, where a64-slight's own generator gave 59.
- A simpler generator, and output a person can read.

**Against**

- Tail calls need `__attribute__((musttail))`, in clang since 13 and GCC
  since 15, and only between functions with the same signature.
- The collector has to find its roots. Most compilers that emit C keep a
  second stack for them, unless collection happens only where nothing is
  live but the arguments.
- The generated C has to stay clear of undefined behaviour. See the traps
  about it.
- Compile time: clang took about 4,000 lines of such C a second. curly
  found gcc takes more than proportionally longer over one long function.
