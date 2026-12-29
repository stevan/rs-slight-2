# From rs-slight-2

- **What a "token" is in a costs table.** The Agent tool reports about the
  size of a sub-agent's context at its end (208,057 for the first step).
  Summed over every request in its log, the same step was 3.9 million, 3.4
  million of them cache reads. A method that compares builds by tokens
  should say which it means.
- **A golden runner that dropped `; args:`.** `method/golden-tests.md` lists
  it, and the `t/run.sh` this project started with didn't pass the arguments
  to the program. The first test to use it found out.
- **A hint between builders can be wrong.** Step 1's builder told step 2's
  where an error's continuation was, and had one case backwards. It was
  cheap to find because the expected output came from the oracle, not from
  either of them. Passing hints on is worth it; trusting them isn't.
- **A green step that breaks a rule.** A small model met a memory rule it
  couldn't keep, wrote a decision marked "open, against CLAUDE.md", and
  finished with every test passing. The tests weren't the gate; reading the
  report was. A lead's brief should say to read the decisions a step added,
  and what to do with one that breaks a rule.
- **A lead that dismissed a real leak.** A builder reported that defining
  classes in a loop grows for ever. The lead tried the form, saw it refused
  inside a function, and marked the report wrong. The function under the form
  is callable, and it does grow; the stepping-back agent found it. A claim of
  a break should come with its program, and a lead shouldn't overrule one
  from a single way of triggering it.
- **A person approved a behaviour that was described wrongly.** A decision
  said a case stops with an error. It does, unless a global has the same name,
  and then it silently runs the wrong function. Run the program before asking
  the person to approve what it does.
- **Wanted programs from one source are too narrow.** All eleven ran, and
  then 3 of 16 ordinary programs ran as written: `and`, `or`, `/`, `>=` and
  `nth` weren't in any of the eleven. The stepping-back review is what showed
  it, and a plan could ask for it halfway.
- **Sub-agents get CLAUDE.md as the session began.** The reviewer reported the
  status as never updated. It had been, five times.
- **A small model wasn't clearly cheaper.** Counting every request, the two
  Haiku steps were 8.7 and 16.6 million tokens and the Sonnet ones 3.9 to
  5.8. The Agent tool's figure hides it.
