//! The evaluator: registers `c`, `e` and `k`, and two kinds of step. Frames
//! are chains of cells on the heap, so recursion is limited by memory and a
//! tail call is one made with no frame of its caller's left.
//!
//! A frame chain ends in `()`. That end is where step 2 will cut: a segment
//! is such a chain, and the meta-stack holds the others.

use std::io::Write;

use crate::builtins::BUILTINS;
use crate::heap::{Heap, Kind};
use crate::resolver::{self, NAMED, REST};
use crate::symbols::{Globals, Symbols};
use crate::word::{Tag, Word};

/// An error of the machine's: `(error kind detail)`.
pub struct Fault {
    pub kind: &'static str,
    pub detail: Word,
}

impl Fault {
    pub fn new(kind: &'static str, detail: Word) -> Fault {
        Fault { kind, detail }
    }
}

/// The most arguments handed to a builtin without making a list of them.
const DIRECT: usize = 4;

pub struct Machine<'o> {
    pub heap: Heap,
    pub syms: Symbols,
    pub globals: Globals,
    pub out: &'o mut dyn Write,
    c: Word,
    e: Word,
    k: Word,
    returning: bool,
    /// A builtin's arguments, while it runs.
    args: Vec<Word>,
    /// Collect before every nth step (D6); 0 for only when needed.
    stress: u64,
    until_stress: u64,
}

impl<'o> Machine<'o> {
    pub fn new(out: &'o mut dyn Write) -> Machine<'o> {
        let mut machine = Machine {
            heap: Heap::new(),
            syms: Symbols::default(),
            globals: Globals::default(),
            out,
            c: Word::NIL,
            e: Word::NIL,
            k: Word::NIL,
            returning: false,
            args: Vec::new(),
            stress: 0,
            until_stress: 0,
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

    fn collect(&mut self) {
        let roots = [self.c, self.e, self.k];
        let globals = self.globals.values.iter().copied();
        self.heap.collect(roots.into_iter().chain(globals));
    }

    /// Runs one top-level form's code.
    pub fn execute(&mut self, code: Word) -> Result<(), Fault> {
        self.c = code;
        self.e = Word::NIL;
        self.k = Word::NIL;
        self.returning = false;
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
                    return Err(Fault::new("out-of-memory", Word::NIL));
                }
            }
            if !self.returning {
                self.step_eval()?;
            } else if self.k != Word::NIL {
                self.step_return()?;
            } else {
                self.c = Word::NIL;
                return Ok(());
            }
        }
    }

    fn give(&mut self, value: Word) {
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
                    let value = (builtin.run)(self, &values[..argc])?;
                    self.give(value);
                    return Ok(());
                }
            }
        }
        let acc = self.start(callee, argc)?;
        self.arguments(args, callee, acc, false)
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
            None if matches!(callee.tag(), Tag::Builtin(_)) => Ok(Word::NIL),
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

    fn apply(&mut self, callee: Word, mut acc: Word) -> Result<(), Fault> {
        if let Tag::Builtin(i) = callee.tag() {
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
                (builtin.run)(self, &args)
            } else {
                Err(Fault::new("arity", callee))
            };
            self.args = args;
            self.give(result?);
            return Ok(());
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
