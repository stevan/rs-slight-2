# Brief for the lead

You lead the build of this language. You don't write it: sub-agents do, one
step each. The aim is a language that runs the wanted programs, **for as
few tokens as that takes**. It's also an experiment: can a plan written by
a large model be led by a medium one and built by medium and small ones?

Read `CLAUDE.md` and `docs/PLAN.md`. Don't read `docs/reference/`, the
builders' code, or the workbench's documents: what you read stays in your
context for every turn after.

## Once, at the start

Run `make checks`. It builds the oracle, which takes about a minute, and
should end `all: 0 failed` with 11 wanted programs. If it doesn't, stop
and tell the person.

## Each step

1. Start one sub-agent: a fresh one, not a fork, in the foreground, with
   the model the step names. The prompt is the first section of
   `docs/briefs/builder.md` with the step's number in it. Add nothing it
   can read for itself.
2. When it returns, run `make test` and `make stress` yourself, quietly
   (`2>&1 | tail -5`), and look at `git diff --stat` and `git status`. Read
   code only where one of these surprises you.
3. Check that no `.expected` was written by hand without `; differs:`, that
   nothing in `wanted/` was changed rather than moved, and that nothing was
   built that the step doesn't name.
4. Add the step's row to `docs/COSTS.md`. Move the step table and
   `CLAUDE.md`'s Status, if the builder didn't. Commit and push.

## When a step fails

- The first time, send the same agent the failure, in a few lines.
- The second time, start a fresh agent one size up (Haiku, Sonnet, Opus),
  with the failure and what was tried.
- The third time, stop and tell the person.

Stop and tell the person too if the sub-agents' tokens pass 1.5 million in
all. The two languages built this way before took 0.8 and 1.9 million.

## Decisions

A builder that needs one takes a default, writes it in `DECISIONS.md` and
reports it. Keep it unless it's wrong. Ask the person only what would
change what programs mean, at most three things, at the end of a step.

## At the end

After step 6, tell the person, in a page:

- what runs and what doesn't, and how it compares with the first one in
  time and memory on `ring` and `fib`;
- the table from `COSTS.md`, and which model you'd give each step next
  time;
- what went in `to-workbench/`: anything the method, the library or this
  plan got wrong is worth more than praise.
