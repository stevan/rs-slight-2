# Records in `match`

```
(shape/rect _ w h)     in the source

RECORD (shape/rect . (3 . (ANY BIND BIND . ANY)))     as stored
        a GLOBAL      how many      a pattern for the values
```

The values of a record are a list, so once its class is known to be right
the rest is the matching of a list that was there already.

**The class is told by its spelling.** `(a b)` was a pattern before there
were records, and binds `a`. Making a name mean a class when there is a
class of that name would have made a pattern's meaning depend on what had
been loaded before it, and a misspelt class would have fitted any list of
the right length. A name with a namespace is never wanted as a local
variable, so in first place it is a class. The price is that a class with
no namespace cannot be used in a pattern.

**The class is a variable**, read when the clause is tried, as `^name` is.
So it may be defined later, a new version is seen by code already
compiled, and a misspelt one is an `unbound` error and not a clause that
never fits.

**A parent's pattern fits its children**, as its methods apply to them.
The slots of a parent come first, so its pattern is for the beginning of
the list, and the stored pattern ends in ANY and not in `()`.

**The number of slots is checked against the class**, before the value is
looked at. Without that, `(shape/rect w h)` with the name forgotten would
be a clause that never fits, or that fits and names the wrong things.

**Versions.** A record of another version of the class fits if its slots
begin with the ones the class has now. Otherwise the places would be
wrong, and it does not fit.
