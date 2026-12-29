# A calculator that reads its sums

- kind: ordinary
- needs: standard input, splitting text, text to numbers, a stack, errors handled
- from: curly's `rpn`, SMOL's `11-rpn`
- ran: python, perl 5.38, curly 4d10e05

Each line of standard input is a sum in reverse Polish notation: whole
numbers, perhaps negative, and `+`, `-`, `*` and `/`, separated by spaces.
`3 4 +` is 7. Division drops any remainder, towards zero: `-7 2 /` is -3.

Print the line, ` = `, and the answer. A line that goes wrong doesn't stop
the program. In place of the answer it says the first thing that went
wrong:

- `error: unknown word ^`
- `error: not enough numbers`
- `error: division by zero`
- `error: too many numbers`, when more than one is left at the end
