# Layer 2: classes, by version and by name

```rust
struct Class {
    name: u32,              // a symbol
    slots: Vec<u32>,        // every slot, the parent's first
    ancestors: Vec<u32>,    // this class, then what it inherits from: names
}
```

**One parent, so slots never move.** A class's slots are its parent's
followed by its own. A slot is therefore at the same place in a class and
in everything that inherits from it, and a reader need know nothing but
the record's own class. With more than one parent a slot's place depends
on the class, and every read becomes a lookup.

**One parent, so the order is given.** What a class inherits from is a
chain, nearest first. There is nothing to linearize.

**Every value has a class.** Those that are not records have a built-in
one, named as `type/of` names them, under a few that group them:

```
any ─┬─ num   str   sym   bool   dict   continuation   address   scheduler
     ├─ list ───── cons   nil
     ├─ function ─ lambda   builtin   generic   class
     └─ record ─── every class made with rec/define
```

**Nothing points back.** The heap has no cycles, and a class that held
its parent and its children would be one. A class names its ancestors; a
record holds the number of its class's version, which is not a reference
at all; a method names the classes it is for. Whatever needs the class
itself looks the name or the number up.

**A class defined again is a new version.** The tables are the one place
here that changes, as the global table is, and this is a system in which
definitions are reloaded while processes hold values. So `classes` is a
list of versions, and a name leads to the latest. A record made before
the change holds the old version's number: its slots are read by name
with the layout it was made with. Methods are for a class by name, so
they apply to records of either. Defining a class again with the same
parent and slots gives the version there already is, which is what
loading a file twice does.

What is not attempted is making an old record into a new one. CLOS does
that by changing the instance in place the next time it is touched, and
there is no in place here.
