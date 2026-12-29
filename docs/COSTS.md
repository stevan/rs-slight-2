# What it cost

A row when a step ends, from what the Agent tool reports. "Again" is how
often a step went back, and to which model.

| Step | Builder | Tokens | Tool uses | Minutes | Again | Wanted running | Lines of Rust and slight |
|---|---|---|---|---|---|---|---|
| 1 | Sonnet | 208,057 | 31 | 19 | no | 1 of 11 | 2,046 |
| 2 | Sonnet | 197,514 | 33 | 20 | no | 4 of 11 | 2,442 |
| 3 | Sonnet | 207,145 | 40 | 11 | no | 6 of 11 | 3,014 |
| 4 | Haiku | 212,901 | 65 | 10 | once, to Haiku | 8 of 11 | 3,457 |
| 5 | Haiku | 324,360 | 74 | 17 | no | 11 of 11 | 4,516 |

"Tokens" is the Agent tool's own figure, which is about the size of the
builder's context when it ended. Counting every request, step 1 was 3.9
million, of which 0.5 million weren't cache reads.

Step 4 went back once: it left the symbols a program makes uncollected,
said so, and passed its tests. Sent back, the same builder fixed it.
