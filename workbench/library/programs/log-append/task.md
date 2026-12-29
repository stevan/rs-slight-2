# Add lines to a log file

- kind: ordinary
- needs: writing files, reading files, functions
- from: a review of curly, December 2026
- ran: python, perl 5.38
- fails: curly 4d10e05 stops at the second line it adds: "open of a file whose handle was dropped without close"; it runs with a `close`

A function is given a message and adds it, as a line, to the end of
`visits.log` in the current directory. It opens the file each time and
leaves nothing open. The file doesn't exist when the program starts.

Call it with `start`, `work` and `stop`. Then read the file and print each
line with its number, `1: start`, and how many there were, `3 lines`.

It looks too small to be worth keeping. It's here because a language with
over 4,000 passing tests couldn't run it.
