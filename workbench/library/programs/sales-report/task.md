# Total some sales by region

- kind: ordinary
- needs: standard input, splitting text, text to numbers, decimals, maps, sorting by a key, formatted output
- from: curly's `report`
- ran: python, perl 5.38, curly 4d10e05

Read comma-separated lines from standard input. The first is a heading:
`region,person,quarter,amount`. No field has a comma or a quote in it, and
an amount has two decimal places.

Print a line for each region, the largest total first, and a last line for
all of them, called `Total`: the name in 8 columns, the total with two
decimal places right-aligned in 12, and its share of the whole as a
percentage with one decimal place, right-aligned in 7, then `%`.

A language without decimals can keep the amounts in cents.
