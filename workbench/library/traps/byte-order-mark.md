# A byte order mark nobody decided about

- where: reading source files, and text a program is given
- met in: the calculator's interpreter version (November 2026), curly (November 2026)

Some editors begin a UTF-8 file with the invisible character U+FEFF. curly
refused such a file and told its author to add a line before it, which is
impossible. A host may also remove the mark silently: JavaScript's
`TextDecoder` does unless it's told not to.

**Instead**, decide: skip it at the start of a file, or refuse it by name.

**A test that finds it**: a one-line program with the mark, and the same
program without.
