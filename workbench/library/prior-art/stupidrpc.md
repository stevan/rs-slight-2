# stupidrpc

- about: protocols between programs, remote calls
- read: October 2026, for a64-slight
- source: Matt S Trout; <https://github.com/mst-ripples>
- used by: a64-slight, in `lib/rpc.slight` (its D225 and D230)

A line protocol for programs and people, after IRC's. Someone can speak it
by hand, which is much of the point.

There were three generations:

1. The early notes: `call`, `cast`, `data`, `done`, `fail`, `barf`,
   `listen` and `notify`, `trap` and `wrap`.
2. Mojo-StupidRPC (2021, Perl), the one implementation of those, and
   Hydling, an IRC bot whose control port speaks it.
3. The `Nexus` (2024 to 2025, JavaScript): `CALL`, `NEXT`, `DONE`, `FAIL`
   and `STOP`, with `outpost`, which reaches other machines over ssh.

a64-slight finished the idea with s-expressions in place of lines.
