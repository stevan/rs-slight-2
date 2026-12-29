//! A value is one 32-bit word, tagged in its low bits:
//!
//! ```text
//! ...............................1   small integer, 31 bits, signed
//! ..............................00   reference: the index of a heap cell
//! pppppppppppppppppppppppppp ssss 10  immediate: subtag and payload
//! ```

pub const INT_MIN: i64 = -(1 << 30);
pub const INT_MAX: i64 = (1 << 30) - 1;

const SPECIAL: u32 = 0;
const SYMBOL: u32 = 1;
const BUILTIN: u32 = 2;
const VAR: u32 = 3;
const GLOBAL: u32 = 4;
const OP: u32 = 5;
/// A class: the number of one of its versions (records.rs).
const CLASS: u32 = 6;
/// A generic function: its number.
const GENERIC: u32 = 7;
/// An address a process asks through: a number that is never used again.
const ADDRESS: u32 = 8;

const fn immediate(sub: u32, payload: u32) -> Word {
    Word((payload << 6) | (sub << 2) | 2)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Word(pub u32);

/// What a word is, for matching on.
pub enum Tag {
    Int(i32),
    Ref,
    Special,
    Symbol(u32),
    Builtin(u32),
    Var(u32),
    Global(u32),
    Op(u32),
    Class(u32),
    Generic(u32),
    Address(u32),
}

impl Word {
    pub const NIL: Word = immediate(SPECIAL, 0);
    pub const TRUE: Word = immediate(SPECIAL, 1);
    pub const FALSE: Word = immediate(SPECIAL, 2);
    /// A marker that is never a user value.
    pub const UNBOUND: Word = immediate(SPECIAL, 3);
    /// The handler that marks a scheduler's prompt: never a user value.
    pub const SCHED: Word = immediate(SPECIAL, 4);

    pub fn int(n: i32) -> Word {
        Word(((n as u32) << 1) | 1)
    }

    pub fn reference(index: usize) -> Word {
        Word((index as u32) << 2)
    }

    pub fn boolean(b: bool) -> Word {
        if b {
            Word::TRUE
        } else {
            Word::FALSE
        }
    }

    pub fn symbol(i: u32) -> Word {
        immediate(SYMBOL, i)
    }
    pub fn builtin(i: u32) -> Word {
        immediate(BUILTIN, i)
    }
    pub fn var(depth: u32) -> Word {
        immediate(VAR, depth)
    }
    pub fn global(slot: u32) -> Word {
        immediate(GLOBAL, slot)
    }
    pub fn op(code: u32) -> Word {
        immediate(OP, code)
    }
    pub fn class(version: u32) -> Word {
        immediate(CLASS, version)
    }
    pub fn generic(n: u32) -> Word {
        immediate(GENERIC, n)
    }
    pub fn address(n: u32) -> Word {
        immediate(ADDRESS, n)
    }

    pub fn is_ref(self) -> bool {
        self.0 & 3 == 0
    }

    pub fn index(self) -> usize {
        debug_assert!(self.is_ref());
        (self.0 >> 2) as usize
    }

    pub fn as_int(self) -> Option<i32> {
        (self.0 & 1 == 1).then_some((self.0 as i32) >> 1)
    }

    /// Only `#false` and `()` count as false.
    pub fn truthy(self) -> bool {
        self != Word::FALSE && self != Word::NIL
    }

    pub fn tag(self) -> Tag {
        if self.0 & 1 == 1 {
            Tag::Int((self.0 as i32) >> 1)
        } else if self.is_ref() {
            Tag::Ref
        } else {
            let payload = self.0 >> 6;
            match (self.0 >> 2) & 15 {
                SYMBOL => Tag::Symbol(payload),
                BUILTIN => Tag::Builtin(payload),
                VAR => Tag::Var(payload),
                GLOBAL => Tag::Global(payload),
                OP => Tag::Op(payload),
                CLASS => Tag::Class(payload),
                GENERIC => Tag::Generic(payload),
                ADDRESS => Tag::Address(payload),
                _ => Tag::Special,
            }
        }
    }
}
