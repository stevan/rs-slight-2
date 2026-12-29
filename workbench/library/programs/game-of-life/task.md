# The game of life

- kind: showpiece
- needs: standard input, nested arrays, loops
- from: curly's `life`, a64-slight's `game-of-life`
- ran: python, perl 5.38, curly 4d10e05

Read a grid from standard input, `#` for a living cell and `.` for a dead
one. Its edges join: the row above the first is the last, and the column
left of the first is the last.

Print five generations, the one that was read being generation 0. Each is
a line `generation 0`, then the grid.

A cell has eight neighbours. In the next generation it lives if three of
them are alive, or if two are and it's alive now.
