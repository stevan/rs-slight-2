//! Interned names, and the global table: the only thing a program can
//! overwrite.

use std::collections::HashMap;

use crate::word::{Tag, Word};

#[derive(Default)]
pub struct Symbols {
    names: Vec<String>,
    ids: HashMap<String, u32>,
}

impl Symbols {
    pub fn intern(&mut self, name: &str) -> Word {
        if let Some(&id) = self.ids.get(name) {
            return Word::symbol(id);
        }
        let id = self.names.len() as u32;
        self.names.push(name.to_string());
        self.ids.insert(name.to_string(), id);
        Word::symbol(id)
    }

    pub fn name(&self, symbol: Word) -> &str {
        match symbol.tag() {
            Tag::Symbol(id) => &self.names[id as usize],
            _ => "?",
        }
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
