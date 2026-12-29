# Summarise a web server's log

- kind: ordinary
- needs: standard input, patterns, maps, sorting by a key, text to numbers, formatted output
- from: a review of curly, December 2026
- ran: python, perl 5.38
- fails: curly 4d10e05 refuses `$1`; it runs with `my ($path, ...) = $line =~ ...` instead

Read log lines from standard input, in the format most web servers write:

    10.0.0.1 - - [10/Oct/2026:13:55:36 +0000] "GET /index.html HTTP/1.1" 200 2326

The path is the second word in the quotes. After them come the status and
the size, where `-` means none. A line in any other shape is counted and
skipped.

Print `8 requests, 1 not understood`. Then a line for each status, in
order: `200: 5`. Then a line for each path, the most requested first and
then alphabetically: the path in 14 columns, the count right-aligned in 3,
and the total size right-aligned in 8.
