# The picture

```
   (defrecord shape/circle (shape/any) (r))
   (defgeneric shape/area (s))
   (defmethod shape/area ((c shape/circle)) ...)

            │  the resolver rewrites each into a call
            ▼
   (define shape/circle (rec/define 'shape/circle 'shape/any '(r)))
   (define shape/area   (gen/define 'shape/area 1))
   (gen/add shape/area '(shape/circle) (lambda (next c) ...))

            │                                    │
            ▼                                    ▼
   classes   every version of every class   generics   methods, and a cache
             name, slots, ancestors                     (classes → methods)
            │                                    │
            ▼                                    ▼
   a class value: called, it makes         a generic function value: called,
   a record                                it finds the classes of its
                                           arguments, looks them up, and
   #<shape/circle "c" 2>                   calls the method
   one cell: (version . values)
```

Two tables in the machine, two new kinds of value that can be called, one
new kind of cell, and three forms in the resolver that are written with
the functions underneath.
