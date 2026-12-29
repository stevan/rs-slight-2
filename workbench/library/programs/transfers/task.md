# Move money between accounts

- kind: ordinary
- needs: standard input, splitting text, text to numbers, maps, errors handled
- from: SMOL's `14-transfers`, curly's `bank`, Ditto's ledger
- ran: python, perl 5.38, curly 4d10e05, rs-slight 54ecf43

Three accounts begin with money in them: ann 100, bob 50 and cy 0. Each
line of standard input asks for a transfer: who gives, who receives, and a
whole number.

A transfer happens completely or not at all. Print each line with `: done`
after it, or `: refused, ` and the first of these that applies:

- `no account dee`, looking at the giver first and then the receiver
- `the amount must be more than 0`
- `bob has only 80`

At the end print each account in alphabetical order with what it has, and
the total, which is the same as at the start.
