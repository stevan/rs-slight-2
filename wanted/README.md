# Wanted programs

Ordinary programs this language should be able to run, each written the
way you'd want to write it. They're the measure of whether the language is
useful, and nothing else in the project speaks for that.

- Write five to ten before step 0, and choose them yourself. Take what
  you'd really write: read a file and count something, search for text a
  user typed, keep a log. Not showpieces.
- `python3 workbench/tools/library.py ordinary` lists some to choose from,
  and `library.py take word-count` brings one here as a task, with its
  input and output, for you to write. Take the ones you'd miss.
- They're allowed not to run yet. `make checks` counts them.
- When one runs **as written**, give it a `.expected` and move it to
  `examples/`, where it's a test from then on. Its `.stdin` and `.args`
  files, if it has them, go too.
- Changing one to suit the language is the person's decision, never a
  side effect of a step.
- Add one when you reach for the language and it can't do what you wanted.
