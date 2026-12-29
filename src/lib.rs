//! slight: a small Lisp on a register machine. No dependencies (D5).

mod builtins;
mod heap;
mod machine;
mod printer;
mod records;
mod reader;
mod resolver;
mod sched;
mod symbols;
mod word;

use std::io::Write;

use machine::Machine;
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

    /// Sets `@ARGV`. An argument that reads as a number is one, as in the
    /// first rs-slight.
    pub fn args(&mut self, args: &[String]) {
        let m = &mut self.machine;
        let list = args.iter().rev().fold(Word::NIL, |rest, arg| {
            let arg = match arg.parse::<f64>() {
                Ok(x) => m.heap.number(x, false),
                Err(_) => m.heap.string(arg, false),
            };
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

    /// Collects now, with nothing running, so that what's left is what is
    /// held (D21).
    pub fn collect(&mut self) {
        self.machine.collect();
    }

    /// The names the table holds now: the pinned ones and those made while
    /// running that nothing has freed yet.
    pub fn symbol_count(&self) -> usize {
        self.machine.syms.count()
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
            let code = Resolver::new(&mut m.heap, &mut m.syms, &mut m.globals, &m.records, prelude)
                .top(form)?;
            m.heap.end_load();
            m.execute(code).map_err(|payload| unhandled(m, payload))?;
        }
        Ok(())
    }
}

fn unhandled(m: &mut Machine, payload: Word) -> String {
    let mut text = "unhandled: ".to_string();
    printer::write(&mut text, &m.heap, &m.syms, &m.records, payload);
    text
}
