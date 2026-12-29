# The next method

```
cache entry:   (square-method  rect-method  shape-method)

square-method is called with   next = (rect-method shape-method)
(gen/next next s)       calls  rect-method   with   next = (shape-method)
```

A method is given one argument before its own: the methods after it.
`gen/next` calls the head of that list with the tail. So "the next
method" is a pair that already exists in the cache, and calling it
allocates nothing and needs no closure. It is the same convention as a
function that calls itself being passed itself, and for the same reason.

The arguments are given again in the call. CLOS's `call-next-method` can
pass them on unseen, which here would need either a hidden closure for
each call or a look up the stack.
