# An incremental approach to compiler construction

- about: how to order the work, compilers
- read: for a64-slight, whose first plan (October 2026) follows it
- source: Abdulaziz Ghuloum, "An Incremental Approach to Compiler Construction", 2006
- used by: a64-slight, and this workbench's method since

The first step compiles one integer to a program that prints it. Every
step after adds one feature, end to end, with all the tests passing. No
step is "the parser" or "the backend".

`method/PROCESS.md`, "A working compiler at the end of every step", says
what following it was like.
