//! The evaluator: registers `c`, `e` and `k`, and two kinds of step. Frames
//! are chains of cells on the heap, so recursion is limited by memory and a
//! tail call is one made with no frame of its caller's left.
//!
//! A frame chain ends in `()`, and is one segment. `k` is the current one, and
//! `m` the meta-stack of those beneath it, each with the handler that was
//! installed above it. `handle`, `perform` and `resume` move whole segments,
//! so they cost the same however deep the stack is. A process is the segments
//! above its scheduler's prompt (see `sched`).

use std::io::Write;

use crate::builtins::{equal, BUILTINS};
use crate::heap::{Heap, Kind};
use crate::records::Records;
use crate::resolver::{self, NAMED, REST};
use crate::sched::{Addresses, Sched, Stack};
use crate::symbols::{Globals, Symbols};
use crate::word::{Tag, Word};

/// What stops a step: an error of the machine's, performed as
/// `(error kind detail)`; a payload to perform as it is; or one that there
/// was no handler for.
pub enum Fault {
    Error(&'static str, Word),
    Raise(Word),
    Unhandled(Word),
}

impl Fault {
    pub fn new(kind: &'static str, detail: Word) -> Fault {
        Fault::Error(kind, detail)
    }
}

/// The most arguments handed to a builtin without making a list of them.
const DIRECT: usize = 4;

pub struct Machine<'o> {
    pub heap: Heap,
    pub syms: Symbols,
    pub globals: Globals,
    /// Classes and generic functions (records.rs).
    pub records: Records,
    pub out: &'o mut dyn Write,
    c: Word,
    e: Word,
    k: Word,
    m: Word,
    returning: bool,
    /// The `proc/run`s under way, the innermost last.
    pub(crate) scheds: Vec<Sched>,
    /// A builtin's arguments, while it runs.
    args: Vec<Word>,
    /// Collect before every nth step (D6); 0 for only when needed.
    stress: u64,
    until_stress: u64,
    /// The addresses processes ask through (sched.rs).
    pub(crate) addresses: Addresses,
}

impl<'o> Machine<'o> {
    pub fn new(out: &'o mut dyn Write) -> Machine<'o> {
        let mut syms = Symbols::default();
        let records = Records::new(&mut syms);
        let mut machine = Machine {
            heap: Heap::new(),
            syms,
            globals: Globals::default(),
            records,
            out,
            c: Word::NIL,
            e: Word::NIL,
            k: Word::NIL,
            m: Word::NIL,
            returning: false,
            scheds: Vec::new(),
            args: Vec::new(),
            stress: 0,
            until_stress: 0,
            addresses: Addresses::default(),
        };
        for (i, builtin) in BUILTINS.iter().enumerate() {
            let name = machine.syms.intern(builtin.name);
            let slot = machine.globals.slot(name);
            machine.globals.values[slot as usize] = Word::builtin(i as u32);
        }
        machine
    }

    pub fn set_stress(&mut self, every: u64) {
        self.stress = every;
        self.until_stress = every;
    }

    pub(crate) fn collect(&mut self) {
        let roots = [self.c, self.e, self.k, self.m];
        let globals = self.globals.values.iter().copied();
        let processes = self.scheds.iter().flat_map(Sched::roots);
        let args = self.args.iter().copied();
        let records = self.records.roots();
        self.heap.collect(
            roots
                .into_iter()
                .chain(globals)
                .chain(processes)
                .chain(args)
                .chain(records),
        );
        let heap = &self.heap;
        self.syms.free_unreachable(|id| heap.symbol_live(id));
        self.addresses.free_unreachable(|id| heap.address_live(id));
    }

    /// Runs one top-level form's code. An error is the payload that nothing
    /// handled.
    pub fn execute(&mut self, code: Word) -> Result<(), Word> {
        self.c = code;
        self.e = Word::NIL;
        self.k = Word::NIL;
        self.m = Word::NIL;
        self.returning = false;
        self.scheds.clear();
        loop {
            let mut due = self.heap.begin_step();
            if self.stress > 0 {
                self.until_stress -= 1;
                if self.until_stress == 0 {
                    self.until_stress = self.stress;
                    due = true;
                }
            }
            if due {
                self.collect();
                if self.heap.exhausted() {
                    // Not performed: a handler couldn't make room.
                    return Err(self.error("out-of-memory", Word::NIL));
                }
            }
            let stepped = if !self.returning {
                self.step_eval()
            } else if self.k != Word::NIL {
                self.step_return()
            } else if self.m != Word::NIL {
                if self.at_prompt() {
                    self.finish(Ok(self.c))
                } else {
                    // A body has finished: its value goes to `handle`'s
                    // caller.
                    self.leave_segment();
                    Ok(())
                }
            } else {
                self.c = Word::NIL;
                return Ok(());
            };
            if let Err(fault) = stepped {
                self.throw(fault)?;
            }
        }
    }

    pub(crate) fn error(&mut self, kind: &str, detail: Word) -> Word {
        let error = self.syms.intern("error");
        let kind = self.syms.intern(kind);
        let detail = self.heap.cons(detail, Word::NIL);
        let rest = self.heap.cons(kind, detail);
        self.heap.cons(error, rest)
    }

    /// The payload a fault is performed as.
    pub(crate) fn payload(&mut self, fault: Fault) -> Result<Word, Fault> {
        match fault {
            Fault::Error(kind, detail) => Ok(self.error(kind, detail)),
            Fault::Raise(payload) => Ok(payload),
            unhandled => Err(unhandled),
        }
    }

    /// Performs a fault. `k` is what was waiting for the value of whatever
    /// failed, so a handler can resume with a replacement.
    fn throw(&mut self, mut fault: Fault) -> Result<(), Word> {
        loop {
            let payload = match fault {
                Fault::Error(kind, detail) => self.error(kind, detail),
                Fault::Raise(payload) => payload,
                Fault::Unhandled(payload) => return Err(payload),
            };
            match self.perform(payload) {
                Ok(()) => return Ok(()),
                // The handler couldn't be called, or the next process has an
                // error waiting. Each turn takes a handler or a process's
                // turn off, so this ends.
                Err(next) => fault = next,
            }
        }
    }

    /// Puts `k` on the meta-stack under `handler`.
    fn enter_segment(&mut self, handler: Word) {
        let below = self.heap.alloc(Kind::Frame, self.k, self.m);
        self.m = self.heap.alloc(Kind::Prompt, handler, below);
    }

    /// Whether the segment beneath is a scheduler, not a `handle`.
    fn at_prompt(&self) -> bool {
        self.heap.car(self.m) == Word::SCHED
    }

    /// The scheduler's prompt, with nothing above it yet.
    pub(crate) fn enter_prompt(&mut self) {
        self.enter_segment(Word::SCHED);
        self.k = Word::NIL;
    }

    /// Cuts off everything above the nearest scheduler's prompt. It costs by
    /// the handlers in between, not by how deep the calls are.
    pub(crate) fn suspend(&mut self) -> Stack {
        let k = std::mem::replace(&mut self.k, Word::NIL);
        let mut segments = Word::NIL;
        if !self.at_prompt() {
            segments = self.m;
            let mut at = self.m;
            loop {
                let below = self.heap.cdr(at);
                at = self.heap.cdr(below);
                if self.heap.car(at) == Word::SCHED {
                    self.heap.set_cdr(below, Word::NIL);
                    break;
                }
            }
            self.m = at;
        }
        Stack { k, segments }
    }

    /// Joins a suspended process back on, above the prompt.
    pub(crate) fn restore(&mut self, stack: Stack) {
        self.k = stack.k;
        if stack.segments != Word::NIL {
            let mut at = stack.segments;
            loop {
                let below = self.heap.cdr(at);
                at = self.heap.cdr(below);
                if at == Word::NIL {
                    self.heap.set_cdr(below, self.m);
                    break;
                }
            }
            self.m = stack.segments;
        }
    }

    /// Goes back to the segment beneath, and gives the handler between.
    pub(crate) fn leave_segment(&mut self) -> Word {
        let [handler, below] = self.heap.get(self.m);
        let [k, rest] = self.heap.get(below);
        self.heap.free(self.m);
        self.heap.free(below);
        self.k = k;
        self.m = rest;
        handler
    }

    pub fn handle(&mut self, thunk: Word, handler: Word) -> Result<(), Fault> {
        self.enter_segment(handler);
        self.k = Word::NIL;
        self.invoke(thunk, &[])
    }

    pub fn perform(&mut self, payload: Word) -> Result<(), Fault> {
        if self.m == Word::NIL {
            return Err(Fault::Unhandled(payload));
        }
        if self.at_prompt() {
            // Nothing in the process handled it, so it's the process's end.
            let error = self.syms.intern("error");
            let payload = if self.heap.is_pair(payload) && self.heap.car(payload) == error {
                payload
            } else {
                self.error("unhandled", payload)
            };
            return self.finish(Err(payload));
        }
        let frames = self.k;
        let handler = self.leave_segment();
        let continuation = self.heap.alloc(Kind::Cont, handler, frames);
        self.invoke(handler, &[payload, continuation])
    }

    pub fn resume(&mut self, continuation: Word, value: Word) -> Result<(), Fault> {
        if self.heap.kind(continuation) != Some(Kind::Cont) {
            return Err(Fault::new("not-a-continuation", continuation));
        }
        let [handler, frames] = self.heap.get(continuation);
        if frames == Word::UNBOUND {
            return Err(Fault::new("dead-continuation", continuation));
        }
        // The frames have one owner: from here, `k`.
        self.heap.set_car(continuation, Word::NIL);
        self.heap.set_cdr(continuation, Word::UNBOUND);
        self.enter_segment(handler);
        self.k = frames;
        self.give(value);
        Ok(())
    }

    /// A call the machine makes itself, of values it already has.
    pub(crate) fn invoke(&mut self, callee: Word, args: &[Word]) -> Result<(), Fault> {
        let mut acc = self.start(callee, args.len())?;
        for &arg in args {
            acc = self.heap.cons(arg, acc);
        }
        self.apply(callee, acc)
    }

    /// Runs a builtin, and gives its value unless it has gone elsewhere.
    fn builtin(&mut self, i: u32, args: &[Word]) -> Result<(), Fault> {
        let value = (BUILTINS[i as usize].run)(self, args)?;
        if value != Word::UNBOUND {
            self.give(value);
        }
        Ok(())
    }

    /// Whether `value` fits a pattern, consing what it binds onto `env`. A
    /// `^name` is looked up in `e`, outside the match. The recursion is no
    /// deeper than the pattern, which is code (D7).
    fn fits(&mut self, pattern: Word, value: Word, env: &mut Word) -> Result<bool, Fault> {
        if !self.heap.is_pair(pattern) {
            return Ok(if pattern == Word::op(resolver::ANY) {
                true
            } else if pattern == Word::op(resolver::BIND) {
                *env = self.heap.cons(value, *env);
                true
            } else {
                equal(self, pattern, value)
            });
        }
        let [head, rest] = self.heap.get(pattern);
        Ok(match head.tag() {
            Tag::Op(resolver::QUOTE) => equal(self, rest, value),
            Tag::Op(resolver::CARET) => match (self.atom(rest), rest.tag()) {
                (Some(wanted), _) => equal(self, wanted, value),
                (None, Tag::Global(slot)) => {
                    return Err(Fault::new("unbound", self.globals.name(slot)));
                }
                (None, _) => unreachable!("a variable"),
            },
            Tag::Op(resolver::RECORD) => return self.fits_record(rest, value, env),
            _ => {
                let [mut items, tail] = self.heap.get(rest);
                let mut value = value;
                while items != Word::NIL {
                    let [item, after] = self.heap.get(items);
                    if !self.heap.is_pair(value) {
                        return Ok(false);
                    }
                    let [first, others] = self.heap.get(value);
                    if !self.fits(item, first, env)? {
                        return Ok(false);
                    }
                    (items, value) = (after, others);
                }
                if tail == Word::NIL {
                    value == Word::NIL
                } else {
                    self.fits(tail, value, env)?
                }
            }
        })
    }

    /// Whether `value` is a record of a class that fits the pattern's: its
    /// class is looked up, and its arity checked, before the value is. The
    /// pattern is `(class arity . list)`, as the resolver makes it.
    fn fits_record(&mut self, pattern: Word, value: Word, env: &mut Word) -> Result<bool, Fault> {
        let [class, rest] = self.heap.get(pattern);
        let [arity, list] = self.heap.get(rest);
        let Tag::Global(slot) = class.tag() else {
            unreachable!("a record pattern names a global");
        };
        let class = self.globals.values[slot as usize];
        if class == Word::UNBOUND {
            return Err(Fault::new("unbound", self.globals.name(slot)));
        }
        let Tag::Class(wanted) = class.tag() else {
            return Err(Fault::new("not-a-class", class));
        };
        let arity = arity.as_int().expect("an arity") as usize;
        let (count, has_rest) = (arity >> 1, arity & 1 == 1);
        let slots = self.records.versions[wanted as usize].slots.len();
        if (has_rest && count > slots) || (!has_rest && count != slots) {
            return Err(Fault::new("arity", class));
        }
        if self.heap.kind(value) != Some(Kind::Record) {
            return Ok(false);
        }
        let theirs = self.heap.car(value).as_int().expect("a version") as usize;
        if !self.records.is_a(theirs, wanted as usize) {
            return Ok(false);
        }
        let values = self.heap.cdr(value);
        self.fits(list, values, env)
    }

    pub(crate) fn give(&mut self, value: Word) {
        self.c = value;
        self.returning = true;
    }

    fn evaluate(&mut self, code: Word) {
        self.c = code;
        self.returning = false;
    }

    /// The value of code that needs no step: a literal, a variable, a
    /// global with a value or a quotation.
    fn atom(&self, code: Word) -> Option<Word> {
        match code.tag() {
            Tag::Var(depth) => {
                let mut env = self.e;
                for _ in 0..depth {
                    env = self.heap.cdr(env);
                }
                Some(self.heap.car(env))
            }
            Tag::Global(slot) => {
                Some(self.globals.values[slot as usize]).filter(|&v| v != Word::UNBOUND)
            }
            Tag::Ref if self.heap.is_pair(code) => {
                let [head, rest] = self.heap.get(code);
                (head == Word::op(resolver::QUOTE)).then_some(rest)
            }
            _ => Some(code),
        }
    }

    /// An atom, or a pure builtin of atoms: `(< n 2)` needs no frame. One
    /// that fails is left to be evaluated the long way, which raises the
    /// error where it belongs.
    fn simple(&mut self, code: Word) -> Option<Word> {
        if let Some(value) = self.atom(code) {
            return Some(value);
        }
        if !self.heap.is_pair(code) {
            return None;
        }
        let [head, parts] = self.heap.get(code);
        let argc = head.as_int()? as usize;
        let [callee, rest] = self.heap.get(parts);
        let Tag::Builtin(i) = self.atom(callee)?.tag() else {
            return None;
        };
        let builtin = &BUILTINS[i as usize];
        if !builtin.pure || argc > DIRECT || builtin.arity.is_some_and(|n| n != argc) {
            return None;
        }
        let values = self.atoms(rest)?;
        (builtin.run)(self, &values[..argc]).ok()
    }

    /// The values of up to `DIRECT` arguments, if all are atoms.
    fn atoms(&self, mut list: Word) -> Option<[Word; DIRECT]> {
        let mut values = [Word::NIL; DIRECT];
        let mut n = 0;
        while list != Word::NIL {
            let [code, rest] = self.heap.get(list);
            values[n] = self.atom(code)?;
            n += 1;
            list = rest;
        }
        Some(values)
    }

    fn push(&mut self, kind: Kind, first: Word, others: &[Word]) {
        let mut below = self.k;
        for &field in others.iter().rev() {
            below = self.heap.alloc(Kind::Frame, field, below);
        }
        self.k = self.heap.alloc(kind, first, below);
    }

    /// Takes the top frame off and frees it: nothing else can reach it.
    fn pop<const N: usize>(&mut self) -> [Word; N] {
        let mut fields = [Word::NIL; N];
        for field in &mut fields {
            let [value, below] = self.heap.get(self.k);
            self.heap.free(self.k);
            *field = value;
            self.k = below;
        }
        fields
    }

    fn step_eval(&mut self) -> Result<(), Fault> {
        let code = self.c;
        if let Some(value) = self.atom(code) {
            self.give(value);
            return Ok(());
        }
        if let Tag::Global(slot) = code.tag() {
            return Err(Fault::new("unbound", self.globals.name(slot)));
        }
        let [head, rest] = self.heap.get(code);
        if head.as_int().is_some() {
            return self.call(code);
        }
        let Tag::Op(op) = head.tag() else {
            unreachable!("code is an opcode or a call");
        };
        match op {
            resolver::IF => {
                let [test, arms] = self.heap.get(rest);
                match self.simple(test) {
                    Some(value) => {
                        let [then, otherwise] = self.heap.get(arms);
                        self.c = if value.truthy() { then } else { otherwise };
                    }
                    None => {
                        self.push(Kind::If, arms, &[self.e]);
                        self.c = test;
                    }
                }
            }
            resolver::LAMBDA => {
                let closure = self.heap.alloc(Kind::Closure, rest, self.e);
                self.give(closure);
            }
            resolver::DO => {
                let [first, others] = self.heap.get(rest);
                if others != Word::NIL {
                    self.push(Kind::Seq, others, &[self.e]);
                }
                self.c = first;
            }
            resolver::LET => {
                let [value, body] = self.heap.get(rest);
                match self.simple(value) {
                    Some(value) => {
                        self.e = self.heap.cons(value, self.e);
                        self.c = body;
                    }
                    None => {
                        self.push(Kind::Let, body, &[self.e]);
                        self.c = value;
                    }
                }
            }
            resolver::MATCH => {
                let [subject, clauses] = self.heap.get(rest);
                self.push(Kind::Match, clauses, &[self.e]);
                match self.simple(subject) {
                    Some(value) => self.give(value),
                    None => self.c = subject,
                }
            }
            resolver::DEFINE => {
                let [slot, value] = self.heap.get(rest);
                self.push(Kind::Define, slot, &[]);
                self.c = value;
            }
            _ => unreachable!("no such opcode"),
        }
        Ok(())
    }

    fn step_return(&mut self) -> Result<(), Fault> {
        let value = self.c;
        match self.heap.kind(self.k) {
            Some(Kind::If) => {
                let [arms, env] = self.pop();
                let [then, otherwise] = self.heap.get(arms);
                self.e = env;
                self.evaluate(if value.truthy() { then } else { otherwise });
            }
            Some(Kind::Seq) => {
                let [first, others] = self.heap.get(self.heap.car(self.k));
                let env_cell = self.heap.cdr(self.k);
                self.e = self.heap.car(env_cell);
                if others == Word::NIL {
                    self.pop::<2>();
                } else {
                    self.heap.set_car(self.k, others);
                }
                self.evaluate(first);
            }
            Some(Kind::Let) => {
                let [body, env] = self.pop();
                self.e = self.heap.cons(value, env);
                self.evaluate(body);
            }
            Some(Kind::Define) => {
                let [slot] = self.pop();
                let slot = slot.as_int().expect("a slot") as u32;
                self.globals.values[slot as usize] = value;
                self.give(self.globals.name(slot));
            }
            Some(Kind::Match) => {
                // Fields: the clauses left, env. A step tries one of them,
                // and the subject stays in `c` for the next.
                let clauses = self.heap.car(self.k);
                self.e = self.heap.car(self.heap.cdr(self.k));
                if clauses == Word::NIL {
                    self.pop::<2>();
                    return Err(Fault::new("no-match", value));
                }
                let [clause, others] = self.heap.get(clauses);
                let [pattern, body] = self.heap.get(clause);
                if pattern == Word::op(resolver::AGAIN) {
                    // `recv`'s last clause: the message goes to
                    // `proc/dead-letter`, and then the `recv` runs again.
                    let [letter, again] = self.heap.get(body);
                    let Some(letter) = self.atom(letter) else {
                        let Tag::Global(slot) = letter.tag() else {
                            unreachable!("a global");
                        };
                        return Err(Fault::new("unbound", self.globals.name(slot)));
                    };
                    self.pop::<2>();
                    self.push(Kind::Seq, again, &[self.e]);
                    return self.invoke(letter, &[value]);
                }
                let mut env = self.e;
                match self.fits(pattern, value, &mut env) {
                    Ok(true) => {
                        self.pop::<2>();
                        self.e = env;
                        self.evaluate(body);
                    }
                    Ok(false) => self.heap.set_car(self.k, others),
                    Err(fault) => {
                        self.pop::<2>();
                        return Err(fault);
                    }
                }
            }
            Some(Kind::Call) => {
                // Fields: where it has got to, callee, arguments, env.
                let at_callee = self.heap.cdr(self.k);
                let at_acc = self.heap.cdr(at_callee);
                let position = self.heap.car(self.k);
                let mut callee = self.heap.car(at_callee);
                self.e = self.heap.car(self.heap.cdr(at_acc));
                let (acc, args) = if callee == Word::UNBOUND {
                    // The value is the callee, and the position the call.
                    let [argc, parts] = self.heap.get(position);
                    let argc = argc.as_int().expect("a call") as usize;
                    callee = value;
                    let acc = self.start(callee, argc)?;
                    self.heap.set_car(at_callee, callee);
                    (acc, self.heap.cdr(parts))
                } else {
                    let acc = self.heap.car(at_acc);
                    (self.heap.cons(value, acc), self.heap.cdr(position))
                };
                return self.arguments(args, callee, acc, true);
            }
            _ => unreachable!("not a frame"),
        }
        Ok(())
    }

    /// `(argc callee . args)`.
    fn call(&mut self, code: Word) -> Result<(), Fault> {
        let [argc, parts] = self.heap.get(code);
        let argc = argc.as_int().expect("a call") as usize;
        let [callee, args] = self.heap.get(parts);
        let Some(callee) = self.simple(callee) else {
            self.push(Kind::Call, code, &[Word::UNBOUND, Word::NIL, self.e]);
            self.evaluate(callee);
            return Ok(());
        };
        // A builtin of atoms needs neither frame nor list.
        if let Tag::Builtin(i) = callee.tag() {
            let builtin = &BUILTINS[i as usize];
            if argc <= DIRECT && builtin.arity.is_none_or(|n| n == argc) {
                if let Some(values) = self.atoms(args) {
                    return self.builtin(i, &values[..argc]);
                }
            }
        }
        match self.start(callee, argc) {
            Ok(acc) => self.arguments(args, callee, acc, false),
            Err(fault) => {
                // As when the callee had to be evaluated: a handler resumes
                // with something to call in its place.
                self.push(Kind::Call, code, &[Word::UNBOUND, Word::NIL, self.e]);
                Err(fault)
            }
        }
    }

    /// Checks the callee, and gives what its arguments are consed onto: a
    /// closure's environment, or an empty list for a builtin. A closure's
    /// arity is checked before the arguments are evaluated, a builtin's
    /// after, as the first rs-slight does.
    fn start(&mut self, callee: Word, argc: usize) -> Result<Word, Fault> {
        match self.heap.kind(callee) {
            Some(Kind::Closure) => {
                let [node, env] = self.heap.get(callee);
                let info = self.heap.car(node).as_int().expect("a lambda");
                let fixed = (info >> 2) as usize;
                if argc < fixed || (argc > fixed && info & REST == 0) {
                    return Err(Fault::new("arity", callee));
                }
                Ok(if info & NAMED != 0 {
                    self.heap.cons(callee, env)
                } else {
                    env
                })
            }
            None if matches!(callee.tag(), Tag::Builtin(_) | Tag::Class(_) | Tag::Generic(_)) => {
                Ok(Word::NIL)
            }
            _ => Err(Fault::new("not-callable", callee)),
        }
    }

    /// Evaluates the arguments from `args` on, then applies. `framed` says
    /// the call's frame is already on top.
    fn arguments(
        &mut self,
        mut args: Word,
        callee: Word,
        mut acc: Word,
        framed: bool,
    ) -> Result<(), Fault> {
        while args != Word::NIL {
            let [code, rest] = self.heap.get(args);
            let Some(value) = self.simple(code) else {
                if framed {
                    let at_callee = self.heap.cdr(self.k);
                    let at_acc = self.heap.cdr(at_callee);
                    self.heap.set_car(self.k, args);
                    self.heap.set_car(at_acc, acc);
                } else {
                    self.push(Kind::Call, args, &[callee, acc, self.e]);
                }
                self.evaluate(code);
                return Ok(());
            };
            acc = self.heap.cons(value, acc);
            args = rest;
        }
        if framed {
            self.pop::<4>();
        }
        self.apply(callee, acc)
    }

    /// The values of an argument list, in order, whose cells are the call's
    /// own and are freed.
    fn drain(&mut self, mut acc: Word) -> Vec<Word> {
        let mut args = Vec::new();
        while acc != Word::NIL {
            let [value, rest] = self.heap.get(acc);
            self.heap.free(acc);
            args.push(value);
            acc = rest;
        }
        args.reverse();
        args
    }

    /// A class called makes a record of its values.
    fn construct(&mut self, class: Word, args: &[Word]) -> Result<(), Fault> {
        let Tag::Class(version) = class.tag() else {
            unreachable!("a class");
        };
        if args.len() != self.records.versions[version as usize].slots.len() {
            return Err(Fault::new("arity", class));
        }
        let mut values = Word::NIL;
        for &arg in args.iter().rev() {
            values = self.heap.cons(arg, values);
        }
        let record = self.heap.alloc(Kind::Record, Word::int(version as i32), values);
        self.give(record);
        Ok(())
    }

    /// A generic function called calls the nearest method for its arguments,
    /// with the methods after it as the first argument.
    fn call_generic(&mut self, callee: Word, args: &[Word]) -> Result<(), Fault> {
        let Tag::Generic(g) = callee.tag() else {
            unreachable!("a generic function");
        };
        let g = g as usize;
        let arity = self.records.generics[g].arity;
        if args.len() < arity {
            return Err(Fault::new("arity", callee));
        }
        let methods = self.records.applicable(&mut self.heap, g, args);
        if !self.heap.is_pair(methods) {
            let name = self.records.generics[g].name;
            let classes: Vec<Word> = args[..arity]
                .iter()
                .map(|&a| self.records.class_name(&self.heap, a))
                .collect();
            let mut detail = Word::NIL;
            for &class in classes.iter().rev() {
                detail = self.heap.cons(class, detail);
            }
            let detail = self.heap.cons(name, detail);
            return Err(Fault::new("no-method", detail));
        }
        let [method, rest] = self.heap.get(methods);
        let mut call = vec![rest];
        call.extend_from_slice(args);
        self.invoke(method, &call)
    }

    /// `next-method`: the first of the methods after the current one, called
    /// with the arguments given again.
    pub(crate) fn next_method(&mut self, next: Word, args: &[Word]) -> Result<Word, Fault> {
        if !self.heap.is_pair(next) {
            return Err(Fault::new("no-next-method", Word::NIL));
        }
        let [method, rest] = self.heap.get(next);
        let mut call = vec![rest];
        call.extend_from_slice(args);
        self.invoke(method, &call)?;
        Ok(Word::UNBOUND)
    }

    fn apply(&mut self, callee: Word, mut acc: Word) -> Result<(), Fault> {
        match callee.tag() {
            Tag::Builtin(i) => {
                let builtin = &BUILTINS[i as usize];
                let mut args = std::mem::take(&mut self.args);
                args.clear();
                while acc != Word::NIL {
                    let [value, rest] = self.heap.get(acc);
                    self.heap.free(acc);
                    args.push(value);
                    acc = rest;
                }
                args.reverse();
                let result = if builtin.arity.is_none_or(|n| n == args.len()) {
                    self.builtin(i, &args)
                } else {
                    Err(Fault::new("arity", callee))
                };
                self.args = args;
                return result;
            }
            Tag::Class(_) => {
                let args = self.drain(acc);
                return self.construct(callee, &args);
            }
            Tag::Generic(_) => {
                let args = self.drain(acc);
                return self.call_generic(callee, &args);
            }
            _ => {}
        }
        let [node, env] = self.heap.get(callee);
        let [info, body] = self.heap.get(node);
        let info = info.as_int().expect("a lambda");
        if info & REST != 0 {
            let mut count = 0;
            let mut at = acc;
            while at != env {
                at = self.heap.cdr(at);
                count += 1;
            }
            let extra = count - (info >> 2) - i32::from(info & NAMED != 0);
            // These cells are this call's own, newest first: turned round
            // in place, they are the list.
            let mut rest = Word::NIL;
            for _ in 0..extra {
                let next = self.heap.cdr(acc);
                self.heap.set_cdr(acc, rest);
                rest = acc;
                acc = next;
            }
            acc = self.heap.cons(rest, acc);
        }
        self.e = acc;
        self.evaluate(body);
        Ok(())
    }
}
