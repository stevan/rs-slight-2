# Find a text in some lines

- kind: ordinary
- needs: arguments, standard input, searching text
- from: a review of curly, December 2026
- ran: python, perl 5.38
- fails: curly 4d10e05 refuses a variable in a pattern, and `$-[0]`; it runs with `index` instead

The text to look for is the program's one argument. Read lines from
standard input and print each that contains it, with its line number and
the column, counted from 1, where it's first found: `2:9: here is a.b in
the middle`. Then print how many lines there were: `3 lines have a.b`.

The text is exactly what the person typed. In `a.b` the dot is a dot, so
`axb` doesn't match, and capitals matter.
