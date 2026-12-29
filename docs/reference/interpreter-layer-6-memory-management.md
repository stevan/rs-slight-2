# Layer 6: memory management

Two mechanisms work together.

**Eager free.** Continuations are one-shot, so a frame is referenced by
exactly one thing: the frame above it, the `k` register, or a continuation
cell. When a frame is popped nothing else can reach it, and it goes
straight back on the free list. The same is true of a builtin's argument
list, of meta-stack entries, and of continuations that only the scheduler
has seen. Ordinary calls and returns therefore produce no garbage.

**Mark and sweep.** Everything else (environments, closures, data) is
reclaimed by a conventional collector, with one rule that keeps it simple:

> The collector runs only between machine steps.

At that moment every live reference is in a register, the global table,
the scheduler, or the set of values that code refers to (below). A step that is building something never has to protect it
from the collector, which removes the most common source of bugs in a
hand-written collector. Allocation never collects; if the free list runs
out mid-step, the heap grows.

That rule has a cost which has to be paid for somewhere. The machine
starts each step with a reserve of free cells, 32 to begin with, and
collects first if it has fewer. A step that needs more than is free when
it starts (`dict/keys` of a large dictionary, `str/split` of a long text,
`code/parse`) runs the free list out, and the heap grows to let it
finish. Cells once added are never given back, so this must not be able
to happen over and over. Three things see to that:

- The heap grows by what the step turns out to need, not by a share of
  its own size: 256 cells, then as many again as it has already added.
  A step that needs n more cells adds fewer than 2n + 256.
- The next step begins with a collection, since most of what the heap
  held was probably dead.
- The reserve is raised to what was free when the step began plus what
  was added, which is at least what the step needed. A step of that size
  never runs the free list out again.

So the heap is bounded by what is live and a few times the largest single
step the program has taken, however long it runs. It used to grow by half
its size whenever the free list ran out, with no collection to follow.
Whether a collection or that growth came first depended on where in the
program's rhythm the free list happened to empty, and a program with a
few hundred live cells and uneven allocation reached hundreds of
megabytes. A loop that allocates the same amount every time round never
showed it, because for such a loop the answer is always the same.

A collection is: mark from the roots, slide live text to the front of the
arena, sweep. Marking follows the second word of each cell in a loop and
queues the first, so long chains (lists, environments, frame chains) need
almost no worklist.

The sweep steps over code. Permanent cells are allocated in blocks of
256, and the heap keeps where each block starts, so a collection costs by
the cells that can be collected and not by how much has been loaded.

The heap grows by half when a collection leaves less than a quarter of it
free, or less than twice the reserve. That leaves it between half and
three quarters full, and where in that range a program settles decides
how much collecting it does: the fuller, the more. A burst of string
allocation triggers a collection even when cells are plentiful.

The heap starts at 6,144 cells (54 KB). The collector's work at each run
is what is live plus the size of the heap, and the libraries' own
closures are a few hundred live cells, so a much smaller start means
many more runs for a program that allocates at all: `fib` was 5% slower
starting from 1,024.

`--gc-stress` collects before every step. The tests run their programs
both ways and require the same answer.

**What is and is not immutable.** Values and environments are never
changed. Frames are updated in place as a call collects its arguments,
which is safe because they have one owner. The heap has no cycles: a
closure that calls itself receives itself as an argument, and global
functions find each other through the global table.
