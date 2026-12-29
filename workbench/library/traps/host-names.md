# A name the host already knows

- where: tables of names kept in a JavaScript object
- met in: the calculator (`toString`, November 2026), a64-slight (`toString`, `constructor`, `valueOf`, November 2026)

A table looked up with `name in table` or `table[name]` also answers for
what every object has. In the calculator `(toString 1 2)` was taken for an
operator, and JavaScript's source for the function went into the generated
C. In a64-slight a function of such a name crashed the compiler.

**Instead**, use a `Map`, or `Object.hasOwn`. In another host, ask what its
tables answer for that nobody put there.

**A test that finds it**: a variable, a function and a field called
`toString`, `constructor` and `__proto__`.
