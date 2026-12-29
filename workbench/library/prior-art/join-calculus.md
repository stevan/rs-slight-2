# The join calculus

- about: concurrency, waiting for several messages
- read: October 2026, for a64-slight (talked over)
- source: Fournet and Gonthier, 1996; JoCaml; Polyphonic C#'s chords; Scala Joins; JErlang
- used by: nobody yet; a64-slight turned it down for its core and kept it for a library

Channels rather than mailboxes, and a reaction that fires when a message
is waiting on every channel of its pattern, taking them all at once. A
message that no pattern takes yet keeps waiting. State is a message on a
private channel.

**Good at** what actors find awkward: barriers, buffers, and taking two
resources together.

**Why it isn't in a64-slight's core.** Messages that wait are selective
receive, which that language removed on purpose. Patterns on values need
guards. And the choice among reactions isn't fixed, where a64-slight
promises a run that can be repeated.

**As a library it fits.** A join object is a process that turns several
messages into one.
