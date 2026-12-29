# Count the words in a text

- kind: ordinary
- needs: standard input, splitting text, maps, sorting by a key, formatted output
- from: curly's `wordfreq`, SMOL's `16-words`
- ran: python, perl 5.38, curly 4d10e05, rs-slight 54ecf43

Read a text from standard input. A word is a run of the letters a to z,
with capitals counted as small letters. Anything else separates words.

Print how many words there are and how many different ones. Then print the
ten most common, a line each: the count, right-aligned in 4 columns, a
space, and the word. The most common comes first, and words as common as
each other are in alphabetical order.

SMOL's version began from a list of words, because it has no way to split
a string. rs-slight has neither patterns nor a sort, and half its program
is those.
