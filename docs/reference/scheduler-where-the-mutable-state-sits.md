# Where the mutable state sits

The queue and mailboxes are ordinary Rust collections outside the cell
heap; the heap itself stays immutable. The collector scans them as roots,
alongside the registers and the global table.

Schedulers are discarded at the start of each top-level form, so none
outlives the form that made it. A continuation that escaped into a global
and is resumed later finds its scheduler gone, and its next effect raises
`not-a-scheduler`.
