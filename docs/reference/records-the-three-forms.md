# The three forms

There are no macros, so the forms are ones the resolver knows, as it
knows `fork`. Each is rewritten into code that calls a function a program
could call itself, and the resolver makes that code directly: nothing is
built as data and resolved again.

| Form | Becomes |
|---|---|
| `(defrecord name (parent) (slot ...))` | `(define name (rec/define 'name 'parent '(slot ...)))` |
| `(defgeneric name (p q))` | `(define name (gen/define 'name 2))` |
| `(defmethod name ((p class) q) body ...)` | `(gen/add name '(class any) (lambda (next p q) body ...))` |
| `(next-method a b)`, in a method | `(gen/next next a b)` |

**`defrecord` and `defgeneric` are definitions.** They end in the same
code as `define`, so the name's text and the comment above it are
remembered as for any definition, the browser shows them, and
`sys/edit-source` accepts them. Like `alias` they are for the top level:
what they define is in the machine's tables as well as in a variable, and
a local variable for it would say something that is not so.

**A generic function chooses by the parameters it is defined with**, up
to four, not counting a rest parameter. A method must have as many. One
that gives a parameter no class is for `any` there, so a generic function
that takes three arguments and cares about the first has methods written
`((w widget) rect focused)`. The classes of the other two are in the
cache's key all the same, which costs an entry for each combination that
occurs and nothing at the call.

**`defmethod` is not a definition.** It is a call that adds to something
already defined, and it is an error if the generic function is not. It
could have made the generic function when there was none, as CLOS does.
But a name has one definition as far as the source tables know, and the
last method evaluated would have become it.

**The next methods are a parameter with a name nobody can write.** The
lambda a method becomes has one parameter before the method's own, named
with a symbol that has spaces in it. `next-method` is a form only where
that parameter is in scope, and refers to it as to any variable: so it
works in a function made inside a method, and a method inside a method
gets its own. Where a program has a variable called `next-method`, that
is what the name means.

**A method's function is named for its generic function**, so a trace
through a method reads `in shape/area`.
