# MMTk's side metadata

- about: garbage collection, memory layout
- read: 16 December 2026, for curly; version 0.33.0, commit 312d68b1
- source: <https://github.com/mmtk/mmtk-core>, `src/util/metadata/side_metadata/`
- used by: nobody yet; a note for when curly's collector is looked at again

MMTk keeps what a collection records about an object, such as its mark, in
tables beside the heap and not in the object. The address of an object's
bit is worked out from the object's own by shifts and an addition, so no
pointer is followed.

**What it buys.** Clearing every mark in a 4 MB chunk is zeroing one range.
A sweep can skip live objects without touching them.

**What it needs.** Blocks at addresses the arithmetic can work from: aligned
chunks that the runtime owns, which `malloc`'s aren't. So it comes with an
allocator of your own or not at all.
