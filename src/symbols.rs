//! Interned names, and the global table: the only thing a program can
//! overwrite.
//!
//! A name read from the program, or made by the machine's own errors, is
//! pinned: it stays for ever, since code refers to it. A name a program
//! makes while it runs (`str/to-sym`, `code/parse`) is not, and the
//! collector frees it once nothing holds it (D21), so that its slot can be
//! given to another name.

use std::collections::HashMap;

use crate::word::{Tag, Word};

#[derive(Default)]
pub struct Symbols {
    /// By id; a freed slot is `None`.
    names: Vec<Option<String>>,
    ids: HashMap<String, u32>,
    /// Ids of names made while running, that may be freed.
    dynamic: Vec<u32>,
    /// Pinned, or freed and not reused yet: `dynamic` says which.
    is_dynamic: Vec<bool>,
    /// Slots a freed name left, to be given to the next new name.
    free: Vec<u32>,
}

impl Symbols {
    /// A name the program or the machine uses for good.
    pub fn intern(&mut self, name: &str) -> Word {
        self.intern_as(name, false)
    }

    /// A name made while running. It is freed once nothing holds it, unless
    /// something pins it first.
    pub fn intern_dynamic(&mut self, name: &str) -> Word {
        self.intern_as(name, true)
    }

    pub fn intern_as(&mut self, name: &str, dynamic: bool) -> Word {
        if let Some(&id) = self.ids.get(name) {
            // Reading a name pins it: code refers to it from now on.
            if !dynamic {
                self.is_dynamic[id as usize] = false;
            }
            return Word::symbol(id);
        }
        let id = match self.free.pop() {
            Some(id) => {
                self.names[id as usize] = Some(name.to_string());
                id
            }
            None => {
                self.names.push(Some(name.to_string()));
                self.is_dynamic.push(false);
                (self.names.len() - 1) as u32
            }
        };
        self.ids.insert(name.to_string(), id);
        self.is_dynamic[id as usize] = dynamic;
        if dynamic {
            self.dynamic.push(id);
        }
        Word::symbol(id)
    }

    pub fn name(&self, symbol: Word) -> &str {
        match symbol.tag() {
            Tag::Symbol(id) => self.names[id as usize].as_deref().unwrap_or("?"),
            _ => "?",
        }
    }

    /// Frees each name made while running that `reachable` says nothing
    /// holds. Called after a collection, with what it found.
    pub fn free_unreachable(&mut self, reachable: impl Fn(u32) -> bool) {
        let mut kept = Vec::with_capacity(self.dynamic.len());
        for id in std::mem::take(&mut self.dynamic) {
            if !self.is_dynamic[id as usize] {
                // Pinned since it was made.
                continue;
            }
            if reachable(id) {
                kept.push(id);
            } else {
                if let Some(name) = self.names[id as usize].take() {
                    self.ids.remove(&name);
                }
                self.is_dynamic[id as usize] = false;
                self.free.push(id);
            }
        }
        self.dynamic = kept;
    }

    /// How many names there are now, pinned or not.
    pub fn count(&self) -> usize {
        self.ids.len()
    }
}

#[derive(Default)]
pub struct Globals {
    pub values: Vec<Word>,
    names: Vec<Word>,
    slots: HashMap<u32, u32>,
}

impl Globals {
    /// The slot for a symbol, made unbound if it's new.
    pub fn slot(&mut self, symbol: Word) -> u32 {
        *self.slots.entry(symbol.0).or_insert_with(|| {
            self.values.push(Word::UNBOUND);
            self.names.push(symbol);
            (self.values.len() - 1) as u32
        })
    }

    pub fn name(&self, slot: u32) -> Word {
        self.names[slot as usize]
    }
}
