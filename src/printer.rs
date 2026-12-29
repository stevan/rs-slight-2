//! Values to text. A loop with a list of what's left to write (D7).

use std::fmt::Write;

use crate::builtins::BUILTINS;
use crate::heap::{Heap, Kind, MAX_TEXT};
use crate::records::Records;
use crate::symbols::Symbols;
use crate::word::{Tag, Word};

enum Job {
    Value(Word),
    /// What follows an item of a list, and what closes it.
    Tail(Word, char),
}

/// Adds `value` to `out` as a program would write it. False if `out` got
/// longer than a string may be, which shared parts can make happen.
pub fn write(out: &mut String, heap: &Heap, syms: &Symbols, records: &Records, value: Word) -> bool {
    let mut jobs = vec![Job::Value(value)];
    while let Some(job) = jobs.pop() {
        let value = match job {
            Job::Value(v) => v,
            Job::Tail(Word::NIL, close) => {
                out.push(close);
                continue;
            }
            Job::Tail(t, close) if heap.is_pair(t) => {
                let [a, b] = heap.get(t);
                out.push(' ');
                jobs.push(Job::Tail(b, close));
                jobs.push(Job::Value(a));
                continue;
            }
            Job::Tail(t, close) => {
                out.push_str(" . ");
                jobs.push(Job::Tail(Word::NIL, close));
                jobs.push(Job::Value(t));
                continue;
            }
        };
        match value.tag() {
            Tag::Int(n) => {
                let _ = write!(out, "{n}");
            }
            Tag::Ref => match heap.kind(value) {
                Some(Kind::Pair) => {
                    let [a, b] = heap.get(value);
                    out.push('(');
                    jobs.push(Job::Tail(b, ')'));
                    jobs.push(Job::Value(a));
                }
                Some(Kind::Record) => {
                    let [version, values] = heap.get(value);
                    let version = version.as_int().expect("a version") as usize;
                    let name = records.versions[version].name;
                    let _ = write!(out, "#<{}", syms.name(name));
                    jobs.push(Job::Tail(values, '>'));
                }
                Some(Kind::Str) => quote(out, heap.text(value)),
                Some(Kind::Float) => {
                    let _ = write!(out, "{}", heap.as_number(value).unwrap_or(0.0));
                }
                Some(Kind::Cont) => out.push_str("#<continuation>"),
                Some(Kind::Dict) => out.push_str("#<dict>"),
                _ => out.push_str("#<lambda>"),
            },
            Tag::Symbol(_) => out.push_str(syms.name(value)),
            Tag::Builtin(i) => {
                let _ = write!(out, "#<builtin {}>", BUILTINS[i as usize].long);
            }
            Tag::Class(v) => {
                let name = records.versions[v as usize].name;
                let _ = write!(out, "#<class {}>", syms.name(name));
            }
            Tag::Generic(g) => {
                let name = records.generics[g as usize].name;
                let _ = write!(out, "#<generic {}>", syms.name(name));
            }
            Tag::Address(_) => out.push_str("#<address>"),
            _ => out.push_str(match value {
                Word::TRUE => "#t",
                Word::FALSE => "#f",
                _ => "()",
            }),
        }
        if out.len() > MAX_TEXT {
            return false;
        }
    }
    true
}

/// As `write`, except that a string on its own is its text.
pub fn display(out: &mut String, heap: &Heap, syms: &Symbols, records: &Records, value: Word) -> bool {
    if heap.kind(value) == Some(Kind::Str) {
        out.push_str(heap.text(value));
        out.len() <= MAX_TEXT
    } else {
        write(out, heap, syms, records, value)
    }
}

fn quote(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\x1b' => out.push_str("\\e"),
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out.push('"');
}
