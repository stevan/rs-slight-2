# The primes up to 1,000

- kind: benchmark
- needs: whole numbers, arrays, loops
- from: curly's `sieve`, a64-slight's `sieve`
- ran: python, perl 5.38, rs-slight 54ecf43
- fails: curly 4d10e05 refuses `scalar(grep { ... } @found)`; it runs with the list put in a variable first

Find the primes from 2 to 1,000. Print how many there are, the first ten,
the last five, and how many pairs of them are two apart, such as 11 and
13.

Eratosthenes' sieve is the usual way, and needs an array that changes. A
language where nothing changes will do it otherwise, and how it does is
the interesting part: rs-slight divides by the primes found so far, and
a64-slight's own example makes a process for each prime.
