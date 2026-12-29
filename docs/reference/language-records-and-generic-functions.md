# Records and generic functions

A record is a value with named slots, made from a class. Like everything
else it is never changed: `rec/with` gives another record.

`(defrecord name (parent) (slot ...))` defines a class, and the class is a
function that makes records: call it with a value for each slot, in order.
A class with no parent is written with `()` where the parent goes.

```lisp
(defrecord shape/any () (name))
(defrecord shape/circle (shape/any) (r))
(defrecord shape/rect (shape/any) (w h))
(define b (shape/rect "box" 2 3))
b                                    ; => #<shape/rect "box" 2 3>
(rec/get b :h)                       ; => 3
(rec/with b :w 10 :h 1)              ; => #<shape/rect "box" 10 1>
b                                    ; => #<shape/rect "box" 2 3>
(eq? b (shape/rect "box" 2 3))       ; => #t
(rec/slots :shape/rect)              ; => (name w h)
(rec/values b)                       ; => ("box" 2 3)
```

A class has at most one parent, and its slots come after its parent's.
Every value has a class, records or not, and `type/is?` asks whether a
value is of a class or of one that inherits from it.

```lisp
(defrecord shape/any () (name))
(defrecord shape/rect (shape/any) (w h))
(define b (shape/rect "box" 2 3))
(type/class b)                       ; => shape/rect
(rec/ancestors b)                    ; => (shape/rect shape/any record any)
(type/is? b :shape/any)              ; => #t
(map type/class (list 1 "s" :s () (list 1) car))   ; => (num str sym nil cons builtin)
(type/is? () :list)                  ; => #t
(type/is? car :function)             ; => #t
```

The classes of other values are the names `type/of` gives, with three
over them: `list` over `cons` and `nil`; `function` over `lambda`,
`builtin`, `generic` and `class`; and `any` over everything.

`match` takes a record apart with a pattern that looks like the call that
makes one: the class, and a pattern for each slot.

```lisp
(defrecord shape/any () (name))
(defrecord shape/circle (shape/any) (r))
(defrecord shape/rect (shape/any) (w h))

(defun shape/size (s)
    (match s
        ((shape/circle _ r)   (* 2 r))
        ((shape/rect _ w h)   (list w h))
        ((shape/any name)     name)))
(map shape/size (list (shape/circle "dot" 2) (shape/rect "box" 2 3) (shape/any "blob")))   ; => (4 (2 3) "blob")

(match (shape/rect "box" 2 3) ((shape/any name) name))              ; => "box"
(match (shape/rect "box" 2 3) ((shape/any name ...more) more))      ; => (2 3)
(match '(shape/any "box") ((shape/any name) name) (_ :not-a-record))   ; => not-a-record
(try (lambda () (match 5 ((shape/rect w h) w))) cadr)               ; => arity
```

- The class must have a namespace. A list pattern whose first name has a
  `/` in it, `(shape/rect ...)`, is for a record; one whose first name has
  none, `(point x y)`, is for a list and binds `point`. So a class to be
  used in `match` needs a name like `geo/point`.
- A pattern for a class fits a record of any class that inherits from it.
  It has a pattern for each of its own class's slots, and the slots the
  other adds are passed over. So put the more particular class first.
- `(shape/rect ..._)` asks only what class it is. `...rest` is a list of
  the slots left, those an inheriting class adds included.
- The wrong number of patterns is the error `(error arity class)` when the
  clause is tried, whatever the value. A name that is not defined is
  `unbound`, and one that is not a class is `not-a-class`.
- A record made before its class was defined again fits only if the slots
  the class has now are the first ones the record has, in the same order.

A generic function is one name for several functions, its methods, and
chooses among them by the classes of its arguments.
`(defgeneric name (parameter ...))` defines one, and the comment above it
is its documentation. `(defmethod name ((parameter class) ...) body ...)`
gives it a method for arguments of those classes.

```lisp
(defrecord shape/any () (name))
(defrecord shape/circle (shape/any) (r))
(defrecord shape/rect (shape/any) (w h))

;; (shape/area s) is how much room a shape takes up.
(defgeneric shape/area (s))
(defmethod shape/area ((c shape/circle)) (* 3 (* (rec/get c :r) (rec/get c :r))))
(defmethod shape/area ((b shape/rect))   (* (rec/get b :w) (rec/get b :h)))

(shape/area (shape/rect "box" 2 3))  ; => 6
(map shape/area (list (shape/circle "dot" 2) (shape/rect "box" 2 3)))   ; => (12 6)
(try (lambda () (shape/area 5)) cdr) ; => (no-method (shape/area num))
(sys/doc :shape/area)                ; => "(shape/area s) is how much room a shape takes up."
```

A parameter written as a name alone is of the class `any`. Of the methods
that apply, the one called is the most specific: the one whose class is
nearest the argument's own. In its body `(next-method argument ...)` calls
the next most specific, and the arguments are given again.

```lisp
(defrecord shape/any () (name))
(defrecord shape/rect (shape/any) (w h))
(defrecord shape/square (shape/rect) ())

(defgeneric describe (x))
(defmethod describe (x)                (list :a-thing))
(defmethod describe ((s shape/any))    (cons (rec/get s :name) (next-method s)))
(defmethod describe ((s shape/square)) (cons :square (next-method s)))

(describe (shape/square "tile" 4 4)) ; => (square "tile" a-thing)
(describe (shape/rect "box" 2 3))    ; => ("box" a-thing)
(describe 42)                        ; => (a-thing)
```

A generic function chooses by every parameter it is defined with, up to
four, not counting a rest parameter. The first decides first: a method
nearer in its first class comes before one nearer in its second.

```lisp
(defrecord a () ())
(defrecord b (a) ())
(defgeneric meet (x y))
(defmethod meet ((x a) (y a)) (list :a-a))
(defmethod meet ((x b) (y a)) (cons :b-a (next-method x y)))
(defmethod meet ((x a) (y b)) (cons :a-b (next-method x y)))
(meet (b) (b))                       ; => (b-a a-b a-a)
(meet (a) (b))                       ; => (a-b a-a)
```

Defining a class again with other slots makes a new version of it under
the same name. A record made before is of the old version: its slots are
read by name as they were, and methods for the class apply to it still.
Defining a generic function again keeps its methods, and a method for the
same classes as one it has takes that one's place.

The three forms are written with functions, which a program can call
itself. `(rec/define name parent slots)` gives a class,
`(gen/define name n)` a generic function that chooses by its first `n`
arguments, and `(gen/add generic classes function)` adds a method. There
the function's first parameter is the methods after it, and
`(gen/next next argument ...)` is what `next-method` becomes.

```lisp
(define point (rec/define :point () '(x y)))
(define total (gen/define :total 1))
(gen/add total '(point) (lambda (next p) (+ (rec/get p :x) (rec/get p :y))))
(gen/add total '(list)  (lambda (next xs) (if (nil? xs) 0 (+ (total (car xs)) (total (cdr xs))))))
(total (list (point 1 2) (point 3 4)))    ; => 10
(gen/methods total)                       ; => ((point) (list))
```

- `defrecord` and `defgeneric` are for the top level, as `alias` is.
  `defrecord-` and `defgeneric-` make private names. A `defmethod` may be
  anywhere, but the generic function must already be defined.
- A record costs one cell and one for each slot; a dictionary with the
  same five keys, fifteen times as much. Use a record for a few named
  things, and a dictionary for a table.
- A record is written `#<class value ...>`, and cannot be read back.
- A record is not a dictionary key.
- The browser shows a class and a generic function with their comment
  and source, but not the methods' source yet.
- [records-design.md](records-design.md) says how this is built.
- `examples/shapes.slight`, `collide.slight`, `expr.slight` and
  `account.slight` are complete programs. The last shows the way to
  something that changes: a process that holds a record, and at each
  message carries on with another.
