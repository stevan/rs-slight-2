# From rs-slight-2

- **What a "token" is in a costs table.** The Agent tool reports about the
  size of a sub-agent's context at its end (208,057 for the first step).
  Summed over every request in its log, the same step was 3.9 million, 3.4
  million of them cache reads. A method that compares builds by tokens
  should say which it means.
- **A golden runner that dropped `; args:`.** `method/golden-tests.md` lists
  it, and the `t/run.sh` this project started with didn't pass the arguments
  to the program. The first test to use it found out.
