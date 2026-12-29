//! Data to code. A local name becomes a count of environment cells, any
//! other a global slot, and every special form an opcode. A call is its
//! argument count, then the callee and arguments. Code is permanent.

use crate::builtins::BUILTINS;
use crate::heap::{Heap, Kind};
use crate::printer;
use crate::records::Records;
use crate::symbols::{Globals, Symbols};
use crate::word::{Tag, Word};

pub const QUOTE: u32 = 0;
pub const IF: u32 = 1;
pub const LAMBDA: u32 = 2;
pub const DO: u32 = 3;
pub const LET: u32 = 4;
pub const DEFINE: u32 = 5;
pub const MATCH: u32 = 6;
/// Patterns. A list is `(LIST items . rest)`, a quoted pair `(QUOTE . it)`,
/// `^name` is `(CARET . variable)`, and any other word is itself.
pub const LIST: u32 = 7;
pub const CARET: u32 = 8;
pub const ANY: u32 = 9;
pub const BIND: u32 = 10;
/// The pattern of the clause `recv` adds, whose "body" is
/// `(proc/dead-letter recv)`: the global, and the list of the `recv` itself.
pub const AGAIN: u32 = 11;
/// A record's pattern: `(RECORD class arity . list)`, where the class is a
/// global, the arity is twice the number of patterns plus one if a rest
/// pattern follows them, and the list is a `LIST` pattern for the values.
pub const RECORD: u32 = 12;

/// The parameter that holds the methods after the current one. Its name has a
/// space, so no program can write it, and `next-method` is a form only where
/// it is in scope (records-the-three-forms).
const NEXT: &str = "next method";

/// In a lambda's first word, above its number of fixed parameters.
pub const REST: i32 = 2;
pub const NAMED: i32 = 1;

/// How deep code may nest (D7). This recurses once a level.
const MAX_DEPTH: usize = 400;

pub struct Resolver<'a> {
    pub heap: &'a mut Heap,
    pub syms: &'a mut Symbols,
    pub globals: &'a mut Globals,
    /// For what a message says of a value.
    pub records: &'a Records,
    /// The Prelude means the builtins, whatever a program calls its own.
    pub prelude: bool,
    scope: Vec<Word>,
    depth: usize,
    next: Word,
    any: Word,
}

impl<'a> Resolver<'a> {
    pub fn new(
        heap: &'a mut Heap,
        syms: &'a mut Symbols,
        globals: &'a mut Globals,
        records: &'a Records,
        prelude: bool,
    ) -> Self {
        let next = syms.intern(NEXT);
        let any = syms.intern("any");
        Resolver {
            heap,
            syms,
            globals,
            records,
            prelude,
            scope: Vec::new(),
            depth: 0,
            next,
            any,
        }
    }

    fn items(&self, mut list: Word) -> Vec<Word> {
        let mut items = Vec::new();
        while self.heap.is_pair(list) {
            let [item, rest] = self.heap.get(list);
            items.push(item);
            list = rest;
        }
        items
    }

    fn complain(&self, what: &str, form: Word) -> String {
        let mut text = format!("{what}: ");
        printer::write(&mut text, self.heap, self.syms, self.records, form);
        text
    }

    fn is_symbol(w: Word) -> bool {
        matches!(w.tag(), Tag::Symbol(_))
    }

    /// The special form a list is, if it is one.
    fn head(&self, form: Word) -> Option<&str> {
        if !self.heap.is_pair(form) {
            return None;
        }
        let head = self.heap.car(form);
        if !Self::is_symbol(head) || self.scope.contains(&head) {
            return None;
        }
        Some(self.syms.name(head)).filter(|name| {
            matches!(
                *name,
                "quote"
                    | "if"
                    | "lambda"
                    | "do"
                    | "let"
                    | "define"
                    | "defun"
                    | "when"
                    | "cond"
                    | "case"
                    | "match"
                    | "fork"
                    | "recv"
                    | "defrecord"
                    | "defgeneric"
                    | "defmethod"
            ) || (*name == "next-method" && self.scope.contains(&self.next))
        })
    }

    fn code(&mut self, a: Word, b: Word) -> Word {
        self.heap.alloc_permanent(Kind::Pair, a, b)
    }

    fn list(&mut self, items: &[Word]) -> Word {
        items
            .iter()
            .rev()
            .fold(Word::NIL, |rest, &x| self.code(x, rest))
    }

    /// Data copied where the collector leaves it alone.
    fn keep(&mut self, datum: Word) -> Word {
        let mut unfilled = Vec::new();
        let copy = self.keep_cell(datum, &mut unfilled);
        while let Some(cell) = unfilled.pop() {
            let [a, b] = self.heap.get(cell);
            let a = self.keep_cell(a, &mut unfilled);
            let b = self.keep_cell(b, &mut unfilled);
            self.heap.set_car(cell, a);
            self.heap.set_cdr(cell, b);
        }
        copy
    }

    fn keep_cell(&mut self, w: Word, unfilled: &mut Vec<Word>) -> Word {
        match self.heap.kind(w) {
            Some(Kind::Pair) => {
                let [a, b] = self.heap.get(w);
                let copy = self.code(a, b);
                unfilled.push(copy);
                copy
            }
            Some(Kind::Str) => {
                let text = self.heap.text(w).to_string();
                self.heap.string(&text, true)
            }
            Some(Kind::Float) => {
                let x = self.heap.as_number(w).unwrap_or(0.0);
                self.heap.float(x, true)
            }
            _ => w,
        }
    }

    /// A form at the top of the file, where `let` makes a global.
    pub fn top(&mut self, form: Word) -> Result<Word, String> {
        match self.head(form) {
            Some("do") => {
                self.deeper()?;
                let items = self.items(self.heap.cdr(form));
                let mut codes = Vec::new();
                for item in items {
                    codes.push(self.top(item)?);
                }
                self.depth -= 1;
                Ok(self.sequence(&codes))
            }
            Some("define" | "let" | "defun") => {
                let (name, value) = self.definition(form, false)?;
                Ok(self.define_as(name, value))
            }
            Some("defrecord") => self.record_definition(form),
            Some("defgeneric") => self.generic_definition(form),
            _ => self.resolve(form),
        }
    }

    /// A global set to a value, as `define` makes it.
    fn define_as(&mut self, name: Word, value: Word) -> Word {
        let slot = self.globals.slot(name);
        let rest = self.code(Word::int(slot as i32), value);
        self.code(Word::op(DEFINE), rest)
    }

    /// `(defrecord name (parent) (slot ...))` defines the class, and the name
    /// is the class. The parent is `()` or a name.
    fn record_definition(&mut self, form: Word) -> Result<Word, String> {
        let shape = "defrecord expects (defrecord name (parent) (slot ...))";
        let items = self.items(form);
        if items.len() != 4 || !Self::is_symbol(items[1]) {
            return Err(self.complain(shape, form));
        }
        let parents = self.list_of_names(items[2], form, shape)?;
        if parents.len() > 1 {
            return Err(self.complain(shape, form));
        }
        let slots = self.list_of_names(items[3], form, shape)?;
        let parent = parents.first().copied().unwrap_or(Word::NIL);
        let slots = if slots.is_empty() {
            Word::NIL
        } else {
            let datum = self.keep(items[3]);
            self.code(Word::op(QUOTE), datum)
        };
        let value = self.builtin_call("rec/define", &[items[1], parent, slots]);
        Ok(self.define_as(items[1], value))
    }

    /// `(defgeneric name (parameter ...))`, with one to four parameters.
    fn generic_definition(&mut self, form: Word) -> Result<Word, String> {
        let shape = "defgeneric expects (defgeneric name (parameter ...))";
        let items = self.items(form);
        if items.len() != 3 || !Self::is_symbol(items[1]) {
            return Err(self.complain(shape, form));
        }
        let params = self.list_of_names(items[2], form, shape)?;
        if params.is_empty() || params.len() > 4 {
            return Err(self.complain(shape, form));
        }
        let arity = Word::int(params.len() as i32);
        let value = self.builtin_call("gen/define", &[items[1], arity]);
        Ok(self.define_as(items[1], value))
    }

    /// The symbols in a list, which may be `()`.
    fn list_of_names(&self, list: Word, form: Word, shape: &str) -> Result<Vec<Word>, String> {
        if list != Word::NIL && !self.heap.is_pair(list) {
            return Err(self.complain(shape, form));
        }
        let items = self.items(list);
        if items.iter().any(|&i| !self.is_plain_name(i)) {
            return Err(self.complain(shape, form));
        }
        Ok(items)
    }

    /// `(defmethod name ((parameter class) parameter ...) body ...)` adds a
    /// method to a generic function. The method's function takes the methods
    /// after it, then the parameters, so `next-method` is a call of
    /// `gen/next` on the first of them.
    fn method(&mut self, form: Word, items: &[Word]) -> Result<Word, String> {
        let shape = "defmethod expects (defmethod name ((parameter class) parameter ...) body ...)";
        if items.len() < 4 || !Self::is_symbol(items[1]) || !(items[2] == Word::NIL || self.heap.is_pair(items[2])) {
            return Err(self.complain(shape, form));
        }
        let mut names = vec![self.next];
        let mut classes = Vec::new();
        for param in self.items(items[2]) {
            if self.is_plain_name(param) {
                names.push(param);
                classes.push(self.any);
                continue;
            }
            match self.items(param).as_slice() {
                [name, class] if self.is_plain_name(*name) && Self::is_symbol(*class) => {
                    names.push(*name);
                    classes.push(*class);
                }
                _ => return Err(self.complain(shape, form)),
            }
        }
        let params = self.heap_list(&names);
        let function = self.lambda(None, params, &items[3..])?;
        let classes = self.heap_list(&classes);
        let datum = self.keep(classes);
        let classes = self.code(Word::op(QUOTE), datum);
        let generic = self.resolve(items[1])?;
        Ok(self.builtin_call("gen/add", &[generic, classes, function]))
    }

    /// `(next-method a ...)` in a method calls the next one with them.
    fn next_method(&mut self, items: &[Word]) -> Result<Word, String> {
        let next = self.resolve(self.next)?;
        let mut args = vec![next];
        for &item in &items[1..] {
            args.push(self.resolve(item)?);
        }
        Ok(self.builtin_call("gen/next", &args))
    }

    /// A list in the heap, for the parts of a form that are made here.
    fn heap_list(&mut self, items: &[Word]) -> Word {
        items
            .iter()
            .rev()
            .fold(Word::NIL, |rest, &x| self.heap.cons(x, rest))
    }

    /// A symbol that names a parameter or slot: no rest marker, which only a
    /// lambda's parameter list has.
    fn is_plain_name(&self, w: Word) -> bool {
        Self::is_symbol(w) && !self.syms.name(w).starts_with("...")
    }

    /// A name a class is: a symbol with a namespace, which a pattern takes as
    /// a record and not as a list (records-records-in-match).
    fn is_class(&self, w: Word) -> bool {
        Self::is_symbol(w) && {
            let name = self.syms.name(w);
            name.contains('/') && !name.starts_with(['^', '.'])
        }
    }

    fn deeper(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(format!("code nested more than {MAX_DEPTH} forms deep"));
        }
        Ok(())
    }

    /// The name a `define`, `let` or `defun` gives, and its value's code.
    /// A local `defun` knows itself by its own name.
    fn definition(&mut self, form: Word, local: bool) -> Result<(Word, Word), String> {
        let items = self.items(form);
        let what = self.syms.name(items[0]).to_string();
        if what == "defun" {
            let name = match items.get(1) {
                Some(&name) if Self::is_symbol(name) => name,
                _ => return Err(self.complain("malformed definition", form)),
            };
            let shape = "defun expects (defun name (params) body ...)";
            if items.len() < 4 || !(items[2] == Word::NIL || self.heap.is_pair(items[2])) {
                return Err(self.complain(shape, form));
            }
            let value = self.lambda(local.then_some(name), items[2], &items[3..])?;
            return Ok((name, value));
        }
        if items.len() != 3 || !Self::is_symbol(items[1]) {
            let shape = format!("{what} expects ({what} name value)");
            return Err(self.complain(&shape, form));
        }
        Ok((items[1], self.resolve(items[2])?))
    }

    fn lambda(&mut self, name: Option<Word>, params: Word, body: &[Word]) -> Result<Word, String> {
        let params = self.items(params);
        let outer = self.scope.len();
        let mut info = 0;
        if let Some(name) = name {
            self.scope.push(name);
            info |= NAMED;
        }
        let mut fixed = 0;
        for (i, &p) in params.iter().enumerate() {
            if !Self::is_symbol(p) {
                return Err(self.complain("parameter is not a symbol", p));
            }
            match self.syms.name(p).strip_prefix("...") {
                Some(rest) => {
                    if rest.is_empty() || i + 1 != params.len() {
                        return Err(
                            self.complain("a rest parameter must be named and come last", p)
                        );
                    }
                    let rest = rest.to_string();
                    let rest = self.syms.intern(&rest);
                    self.scope.push(rest);
                    info |= REST;
                }
                None => {
                    self.scope.push(p);
                    fixed += 1;
                }
            }
        }
        let body = self.body(body)?;
        self.scope.truncate(outer);
        let node = self.code(Word::int(info | (fixed << 2)), body);
        Ok(self.code(Word::op(LAMBDA), node))
    }

    fn sequence(&mut self, codes: &[Word]) -> Word {
        match codes {
            [] => Word::NIL,
            [one] => *one,
            _ => {
                let codes = self.list(codes);
                self.code(Word::op(DO), codes)
            }
        }
    }

    /// Forms run in order, where a name lasts for the rest of them.
    fn body(&mut self, forms: &[Word]) -> Result<Word, String> {
        let outer = self.scope.len();
        let mut parts = Vec::with_capacity(forms.len());
        for (i, &form) in forms.iter().enumerate() {
            if let Some("define" | "let" | "defun") = self.head(form) {
                self.deeper()?;
                let (name, value) = self.definition(form, true)?;
                self.depth -= 1;
                // In the last place there's nothing to see the name.
                let binds = i + 1 < forms.len();
                if binds {
                    self.scope.push(name);
                }
                parts.push((binds, value));
            } else if self.head(form) == Some("fork") && i + 1 < forms.len() {
                // Nothing holds the pid to join with, so it's detached.
                self.deeper()?;
                parts.push((false, self.fork(form, "%fork-detached")?));
                self.depth -= 1;
            } else {
                parts.push((false, self.resolve(form)?));
            }
        }
        self.scope.truncate(outer);
        // From the back: a `let` takes all that follows it as its body.
        let mut after = Vec::new();
        for (binds, code) in parts.into_iter().rev() {
            if binds {
                after.reverse();
                let body = self.sequence(&after);
                let rest = self.code(code, body);
                after = vec![self.code(Word::op(LET), rest)];
            } else {
                after.push(code);
            }
        }
        after.reverse();
        Ok(self.sequence(&after))
    }

    /// A `case` or `match` clause, taken apart.
    fn clause(&self, clause: Word) -> Result<Vec<Word>, String> {
        if !self.heap.is_pair(clause) {
            return Err(self.complain("clause is not a list", clause));
        }
        Ok(self.items(clause))
    }

    /// The subject is bound where nothing can name it, and each value is
    /// compared with it by `eq?`. A written `#true` or `#false` is the test
    /// itself, as in the first rs-slight.
    fn case(&mut self, items: &[Word]) -> Result<Word, String> {
        let subject = self.resolve(items[1])?;
        let eq = BUILTINS.iter().position(|b| b.name == "eq?").expect("eq?");
        self.scope.push(Word::NIL);
        let mut clauses = Vec::new();
        for &clause in &items[2..] {
            let parts = self.clause(clause)?;
            let test = if parts[0] == Word::TRUE || parts[0] == Word::FALSE {
                parts[0]
            } else {
                // The subject is as far down as the value's own names leave
                // it: a value binds none.
                let value = self.resolve(parts[0])?;
                let call = self.list(&[Word::builtin(eq as u32), Word::var(0), value]);
                self.code(Word::int(2), call)
            };
            clauses.push((test, self.body(&parts[1..])?));
        }
        self.scope.pop();
        let body = self.chain(clauses);
        let rest = self.code(subject, body);
        Ok(self.code(Word::op(LET), rest))
    }

    /// `(fork body ...)` starts a process that runs the body.
    fn fork(&mut self, form: Word, spawn: &str) -> Result<Word, String> {
        let items = self.items(form);
        if items.len() < 2 {
            return Err(self.complain("fork expects (fork body ...)", form));
        }
        let thunk = self.lambda(None, Word::NIL, &items[1..])?;
        Ok(self.builtin_call(spawn, &[thunk]))
    }

    /// A call of a builtin, whatever the program calls its own.
    fn builtin_call(&mut self, name: &str, args: &[Word]) -> Word {
        let i = BUILTINS
            .iter()
            .position(|b| b.name == name)
            .expect("a builtin");
        let mut call = vec![Word::builtin(i as u32)];
        call.extend_from_slice(args);
        let parts = self.list(&call);
        self.code(Word::int(args.len() as i32), parts)
    }

    fn matching(&mut self, items: &[Word]) -> Result<Word, String> {
        let subject = self.resolve(items[1])?;
        let clauses = self.clauses(&items[2..])?;
        Ok(self.match_node(subject, &clauses))
    }

    /// A `match` on the next message, with one more clause, which drops it
    /// and comes back to the start.
    fn receive(&mut self, items: &[Word]) -> Result<Word, String> {
        let subject = self.builtin_call("proc/recv", &[]);
        let mut clauses = self.clauses(&items[1..])?;
        let letter = self.syms.intern("proc/dead-letter");
        let letter = Word::global(self.globals.slot(letter));
        let again = self.code(Word::NIL, Word::NIL);
        let drop = self.code(letter, again);
        clauses.push(self.code(Word::op(AGAIN), drop));
        let node = self.match_node(subject, &clauses);
        self.heap.set_car(again, node);
        Ok(node)
    }

    fn match_node(&mut self, subject: Word, clauses: &[Word]) -> Word {
        let clauses = self.list(clauses);
        let rest = self.code(subject, clauses);
        self.code(Word::op(MATCH), rest)
    }

    fn clauses(&mut self, forms: &[Word]) -> Result<Vec<Word>, String> {
        let mut clauses = Vec::new();
        for &clause in forms {
            let parts = self.clause(clause)?;
            let outer = self.scope.len();
            let mut asked = Vec::new();
            let pattern = self.pattern(parts[0], outer, &mut asked)?;
            if let Some(&name) = asked.iter().find(|&n| self.scope[outer..].contains(n)) {
                let name = self.syms.name(name);
                return Err(format!(
                    "a pattern both binds {name} and asks for ^{name}, which is the {name} outside it"
                ));
            }
            let body = self.body(&parts[1..])?;
            self.scope.truncate(outer);
            clauses.push(self.code(pattern, body));
        }
        Ok(clauses)
    }

    /// Puts a name a pattern binds in scope. Those from `outer` on are the
    /// pattern's own, in the order the machine binds them.
    fn bind(&mut self, name: Word, outer: usize) -> Result<Word, String> {
        if self.scope[outer..].contains(&name) {
            let name = self.syms.name(name);
            return Err(format!("a pattern binds {name} twice"));
        }
        self.scope.push(name);
        Ok(Word::op(BIND))
    }

    fn pattern(
        &mut self,
        form: Word,
        outer: usize,
        asked: &mut Vec<Word>,
    ) -> Result<Word, String> {
        if Self::is_symbol(form) {
            let name = self.syms.name(form).to_string();
            if name == "_" {
                return Ok(Word::op(ANY));
            }
            if name.starts_with("...") {
                return Err(self.complain("a rest pattern must come last in a list", form));
            }
            let Some(variable) = name.strip_prefix('^') else {
                return self.bind(form, outer);
            };
            if variable.is_empty() {
                return Err("^ in a pattern must be followed by a variable's name".into());
            }
            let variable = self.syms.intern(variable);
            asked.push(variable);
            // It means what it would outside the match.
            let bound = self.scope.split_off(outer);
            let code = self.resolve(variable);
            self.scope.extend(bound);
            let code = code?;
            return Ok(self.code(Word::op(CARET), code));
        }
        if !self.heap.is_pair(form) {
            return Ok(self.keep(form));
        }
        let items = self.items(form);
        if Self::is_symbol(items[0]) && self.syms.name(items[0]) == "quote" {
            if items.len() != 2 {
                return Err(self.complain("quote expects one argument", form));
            }
            let datum = self.keep(items[1]);
            return Ok(if self.heap.is_pair(datum) {
                self.code(Word::op(QUOTE), datum)
            } else {
                datum
            });
        }
        self.deeper()?;
        let record = self.is_class(items[0]);
        let (patterns, tail) = self.item_patterns(&items[usize::from(record)..], form, outer, asked)?;
        self.depth -= 1;
        if !record {
            let patterns = self.list(&patterns);
            let rest = self.code(patterns, tail);
            return Ok(self.code(Word::op(LIST), rest));
        }
        // A record's values may have more after its patterns unless there's
        // no rest pattern, which then must not be there (records-records-in-
        // match): the stored pattern ends in ANY, which passes them over.
        let has_rest = tail != Word::NIL;
        let tail = if has_rest { tail } else { Word::op(ANY) };
        let count = patterns.len() as i32;
        let patterns = self.list(&patterns);
        let values = self.code(patterns, tail);
        let list = self.code(Word::op(LIST), values);
        let arity = Word::int(2 * count + i32::from(has_rest));
        let class = Word::global(self.globals.slot(items[0]));
        let rest = self.code(arity, list);
        let rest = self.code(class, rest);
        Ok(self.code(Word::op(RECORD), rest))
    }

    /// The patterns of a list's items, and its rest pattern, which is `()`
    /// if there is none.
    fn item_patterns(
        &mut self,
        items: &[Word],
        form: Word,
        outer: usize,
        asked: &mut Vec<Word>,
    ) -> Result<(Vec<Word>, Word), String> {
        let mut patterns = Vec::with_capacity(items.len());
        let mut tail = Word::NIL;
        for (i, &item) in items.iter().enumerate() {
            let name = if Self::is_symbol(item) {
                self.syms.name(item).strip_prefix("...")
            } else {
                None
            };
            let Some(name) = name.map(str::to_string) else {
                patterns.push(self.pattern(item, outer, asked)?);
                continue;
            };
            if i + 1 != items.len() {
                return Err(self.complain("a rest pattern must come last in a list", item));
            }
            tail = match name.as_str() {
                "" => return Err(self.complain("a rest pattern must be named", form)),
                "_" => Word::op(ANY),
                _ => {
                    let name = self.syms.intern(&name);
                    self.bind(name, outer)?
                }
            };
        }
        Ok((patterns, tail))
    }

    /// Tests tried in turn.
    fn chain(&mut self, clauses: Vec<(Word, Word)>) -> Word {
        let mut code = Word::NIL;
        for (test, then) in clauses.into_iter().rev() {
            code = self.branch(test, then, code);
        }
        code
    }

    fn branch(&mut self, test: Word, then: Word, otherwise: Word) -> Word {
        let arms = self.code(then, otherwise);
        let rest = self.code(test, arms);
        self.code(Word::op(IF), rest)
    }

    pub fn resolve(&mut self, form: Word) -> Result<Word, String> {
        if Self::is_symbol(form) {
            if let Some(depth) = self.scope.iter().rev().position(|&s| s == form) {
                return Ok(Word::var(depth as u32));
            }
            let slot = self.globals.slot(form);
            let value = self.globals.values[slot as usize];
            return Ok(match value.tag() {
                Tag::Builtin(_) if self.prelude => value,
                _ => Word::global(slot),
            });
        }
        if !self.heap.is_pair(form) {
            return Ok(self.keep(form));
        }
        self.deeper()?;
        let code = self.compound(form)?;
        self.depth -= 1;
        Ok(code)
    }

    fn compound(&mut self, form: Word) -> Result<Word, String> {
        let special = self.head(form).map(str::to_string);
        let items = self.items(form);
        let code = match special.as_deref() {
            None => {
                let mut codes = Vec::with_capacity(items.len());
                for &item in &items {
                    codes.push(self.resolve(item)?);
                }
                let parts = self.list(&codes);
                self.code(Word::int(codes.len() as i32 - 1), parts)
            }
            Some("quote") => {
                if items.len() != 2 {
                    return Err(self.complain("quote expects one argument", form));
                }
                let datum = self.keep(items[1]);
                if self.heap.is_pair(datum) {
                    self.code(Word::op(QUOTE), datum)
                } else {
                    datum
                }
            }
            Some("if") => {
                if !(3..=4).contains(&items.len()) {
                    return Err(self.complain("if expects (if test then [else])", form));
                }
                let test = self.resolve(items[1])?;
                let then = self.resolve(items[2])?;
                let otherwise = match items.get(3) {
                    Some(&x) => self.resolve(x)?,
                    None => Word::NIL,
                };
                self.branch(test, then, otherwise)
            }
            Some("when") => {
                if items.len() < 3 {
                    return Err(self.complain("when expects (when test body ...)", form));
                }
                let test = self.resolve(items[1])?;
                let then = self.body(&items[2..])?;
                self.branch(test, then, Word::NIL)
            }
            Some("cond") => {
                let mut clauses = Vec::new();
                for &clause in &items[1..] {
                    if !self.heap.is_pair(clause) {
                        return Err(self.complain("clause is not a list", clause));
                    }
                    let parts = self.items(clause);
                    let test = self.resolve(parts[0])?;
                    let then = self.body(&parts[1..])?;
                    clauses.push((test, then));
                }
                self.chain(clauses)
            }
            Some("case") => {
                if items.len() < 2 {
                    let shape = "case expects (case topic (value body ...) ...)";
                    return Err(self.complain(shape, form));
                }
                self.case(&items)?
            }
            Some("match") => {
                if items.len() < 2 {
                    let shape = "match expects (match topic (pattern body ...) ...)";
                    return Err(self.complain(shape, form));
                }
                self.matching(&items)?
            }
            Some("fork") => self.fork(form, "%fork")?,
            Some("defrecord" | "defgeneric") => {
                let name = self.syms.name(items[0]).to_string();
                return Err(self.complain(&format!("{name} is for the top level"), form));
            }
            Some("defmethod") => self.method(form, &items)?,
            Some("next-method") => self.next_method(&items)?,
            Some("recv") => {
                if items.len() < 2 {
                    let shape = "recv expects (recv (pattern body ...) ...)";
                    return Err(self.complain(shape, form));
                }
                self.receive(&items)?
            }
            Some("lambda") => {
                let name = items.get(1).copied().filter(|&n| Self::is_symbol(n));
                let at = 1 + usize::from(name.is_some());
                let list = items
                    .get(at)
                    .is_some_and(|&p| p == Word::NIL || self.heap.is_pair(p));
                if !list || items.len() < at + 2 {
                    let shape = "lambda expects ([name] (params) body ...)";
                    return Err(self.complain(shape, form));
                }
                self.lambda(name, items[at], &items[at + 1..])?
            }
            Some("do") => self.body(&items[1..])?,
            // Not in a sequence, so there's nothing to see the name.
            Some(_) => self.definition(form, true)?.1,
        };
        Ok(code)
    }
}
