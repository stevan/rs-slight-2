# C doesn't say which argument comes first

- where: C that's written by hand or generated
- met in: the calculator, twice (November 2026); a rule in curly since its first step

C may evaluate the arguments of a call in any order, and gcc and clang
differ. So it's wrong to pass a variable and a call that sets it, or two
arguments that can each stop the program.

- `checked(r, __builtin_add_overflow(a, b, &r))` passed every test under
  gcc. Under clang it read `r` before it was set.
- `(+ (/ 1 0) (+ #true 1))` reported a different fault depending on which
  compiler built it.

**Instead**, put each operand in a variable of its own, a statement each,
or use the comma operator, which does have an order.

**A test that finds it**: the whole suite under a second C compiler, and a
program with two operands that fail differently.
