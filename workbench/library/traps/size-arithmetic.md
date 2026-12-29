# A size that is checked too late, or wraps

- where: anything that computes how much memory to ask for
- met in: a64-slight (`str/repeat`, November 2026), rs-slight (`str/repeat`, December 2026), curly (`$#a =`, November 2026)

The length a program asks for is multiplied or added to before it's
compared with the limit. The arithmetic wraps, and a small wrong number
passes the check. Or the thing is built first and measured afterwards.

- In a64-slight, `(str/repeat s 4611686018427387903)` crashed the program.
- In rs-slight, `(str/repeat "aaaaaaaaaa" 1000000000)` built the string and
  then failed an assertion, which nothing could catch.
- In curly, `$#a = 9223372036854775807` overflowed a signed number, and
  stopped correctly only by luck.

**Instead**, compare before computing: `count > limit / length`, not
`count * length > limit`.

**A test that finds it**: every operation that makes something of a given
size, asked for the largest whole number, and for the largest that doesn't
wrap. Both should stop in the language's own words.
