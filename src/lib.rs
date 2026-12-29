//! slight: a small Lisp on a register machine. No dependencies (D5).

mod builtins;
mod heap;
mod machine;
mod printer;
mod reader;
mod resolver;
mod symbols;
mod word;

use std::io::Write;

use machine::{Fault, Machine};
use reader::Reader;
use resolver::Resolver;
use word::Word;

const PRELUDE: &str = include_str!("../lib/Prelude.slight");

pub struct Slight<'o> {
    machine: Machine<'o>,
}

impl<'o> Slight<'o> {
    /// A machine with the Prelude loaded, that prints to `out`.
    pub fn new(out: &'o mut dyn Write) -> Slight<'o> {
        let mut slight = Slight {
            machine: Machine::new(out),
        };
        slight.load(PRELUDE, true).expect("the Prelude runs");
        slight.args(&[]);
        slight
    }

    /// Sets `@ARGV`.
    pub fn args(&mut self, args: &[String]) {
        let m = &mut self.machine;
        let list = args.iter().rev().fold(Word::NIL, |rest, arg| {
            let arg = m.heap.string(arg, false);
            m.heap.cons(arg, rest)
        });
        let name = m.syms.intern("@ARGV");
        let slot = m.globals.slot(name);
        m.globals.values[slot as usize] = list;
        m.heap.end_load();
    }

    /// Collect before every nth step; 0 turns that off (D6).
    pub fn stress(&mut self, every: u64) {
        self.machine.set_stress(every);
    }

    /// The bytes the heap holds now.
    pub fn heap_bytes(&self) -> usize {
        self.machine.heap.bytes()
    }

    /// Runs a program, a top-level form at a time. An error is what to say
    /// after the program's name.
    pub fn run(&mut self, source: &str) -> Result<(), String> {
        self.load(source, false)
    }

    fn load(&mut self, source: &str, prelude: bool) -> Result<(), String> {
        let m = &mut self.machine;
        let mut reader = Reader::new(source);
        while let Some(form) = reader.read(&mut m.heap, &mut m.syms)? {
            let code =
                Resolver::new(&mut m.heap, &mut m.syms, &mut m.globals, prelude).top(form)?;
            m.heap.end_load();
            m.execute(code).map_err(|fault| unhandled(m, fault))?;
        }
        Ok(())
    }
}

fn unhandled(m: &mut Machine, fault: Fault) -> String {
    let error = m.syms.intern("error");
    let kind = m.syms.intern(fault.kind);
    let detail = m.heap.cons(fault.detail, Word::NIL);
    let rest = m.heap.cons(kind, detail);
    let payload = m.heap.cons(error, rest);
    let mut text = "unhandled: ".to_string();
    printer::write(&mut text, &m.heap, &m.syms, payload);
    text
}
