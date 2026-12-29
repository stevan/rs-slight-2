//! Classes, records and generic functions (step 5).
//!
//! A class is a version of a name: every slot, the parent's first, and the
//! names it inherits from, nearest first. A record is a `Record` cell holding
//! the number of its class's version and the list of its values, so reading a
//! slot is walking that list, and the collector and equality need nothing
//! new. A class value is a version's number; a generic function's is its
//! number. Nothing here points back: a class names its ancestors, and a
//! method names its classes (see docs/reference/records-layer-2).
//!
//! The tables hold heap words and symbols, and `roots` gives them to the
//! collector, as globals are (D21).

use std::collections::HashMap;

use crate::heap::{Heap, Kind};
use crate::word::{Tag, Word};

pub struct Version {
    pub name: Word,
    /// Every slot, the parent's first.
    pub slots: Vec<Word>,
    /// This class, then what it inherits from, nearest first.
    pub ancestors: Vec<Word>,
}

pub struct Method {
    pub classes: Vec<Word>,
    pub function: Word,
}

pub struct Generic {
    pub name: Word,
    /// How many parameters it chooses by, from one to four.
    pub arity: usize,
    pub methods: Vec<Method>,
    /// For each combination of classes met, the methods that apply, most
    /// specific first, as a list (see `applicable`).
    cache: HashMap<Vec<u32>, Word>,
}

/// The names of the built-in classes: what `type/class` answers for a value
/// that is not a record. They are pinned, so they are roots of nothing.
pub struct Names {
    pub any: Word,
    pub record: Word,
    pub list: Word,
    pub function: Word,
    pub cons: Word,
    pub nil: Word,
    pub num: Word,
    pub str: Word,
    pub sym: Word,
    pub bool: Word,
    pub dict: Word,
    pub lambda: Word,
    pub builtin: Word,
    pub generic: Word,
    pub class: Word,
    pub address: Word,
    pub continuation: Word,
}

impl Names {
    fn all(&self) -> [Word; 17] {
        [
            self.any,
            self.record,
            self.list,
            self.function,
            self.cons,
            self.nil,
            self.num,
            self.str,
            self.sym,
            self.bool,
            self.dict,
            self.lambda,
            self.builtin,
            self.generic,
            self.class,
            self.address,
            self.continuation,
        ]
    }
}

/// Dispatch keys for values that aren't records: the built-in class's name
/// with this bit set, so that it cannot be a version's number.
const BUILTIN_KEY: u32 = 1 << 30;

pub struct Records {
    pub versions: Vec<Version>,
    /// The latest version of each class, by the name's word.
    latest: HashMap<u32, usize>,
    pub generics: Vec<Generic>,
    /// The latest generic function of each name, by the name's word.
    named: HashMap<u32, usize>,
    pub names: Names,
}

impl Records {
    pub fn new(syms: &mut crate::symbols::Symbols) -> Records {
        let mut name = |s: &str| syms.intern(s);
        let names = Names {
            any: name("any"),
            record: name("record"),
            list: name("list"),
            function: name("function"),
            cons: name("cons"),
            nil: name("nil"),
            num: name("num"),
            str: name("str"),
            sym: name("sym"),
            bool: name("bool"),
            dict: name("dict"),
            lambda: name("lambda"),
            builtin: name("builtin"),
            generic: name("generic"),
            class: name("class"),
            address: name("address"),
            continuation: name("continuation"),
        };
        Records {
            versions: Vec::new(),
            latest: HashMap::new(),
            generics: Vec::new(),
            named: HashMap::new(),
            names,
        }
    }

    /// The latest version of a class of this name, if there is one.
    pub fn latest(&self, name: Word) -> Option<usize> {
        self.latest.get(&name.0).copied()
    }

    /// Whether a name is a class: a built-in one, or one defined.
    pub fn is_class_name(&self, name: Word) -> bool {
        self.names.all().contains(&name) || self.latest.contains_key(&name.0)
    }

    /// Defines a class, or finds the version there already is with the same
    /// parent and slots. `parent` is a version, not a name.
    pub fn define_class(&mut self, name: Word, parent: Option<usize>, own: &[Word]) -> usize {
        let (mut slots, mut ancestors) = match parent {
            Some(p) => (self.versions[p].slots.clone(), self.versions[p].ancestors.clone()),
            None => (Vec::new(), Vec::new()),
        };
        slots.extend_from_slice(own);
        ancestors.insert(0, name);
        if let Some(&v) = self.latest.get(&name.0) {
            if self.versions[v].slots == slots && self.versions[v].ancestors == ancestors {
                return v;
            }
        }
        self.versions.push(Version {
            name,
            slots,
            ancestors,
        });
        let v = self.versions.len() - 1;
        self.latest.insert(name.0, v);
        v
    }

    /// The position of a slot in a version's values, if it has one.
    pub fn slot_index(&self, version: usize, name: Word) -> Option<usize> {
        self.versions[version].slots.iter().position(|&s| s == name)
    }

    /// Whether a record of version `theirs` fits a pattern for class
    /// `wanted`: its class inherits from it, and its slots begin with the
    /// ones the class has now (records-layer-2).
    pub fn is_a(&self, theirs: usize, wanted: usize) -> bool {
        let (them, want) = (&self.versions[theirs], &self.versions[wanted]);
        let n = want.slots.len();
        them.ancestors.contains(&want.name) && them.slots.len() >= n && them.slots[..n] == want.slots[..]
    }

    pub fn define_generic(&mut self, name: Word, arity: usize) -> usize {
        if let Some(&g) = self.named.get(&name.0) {
            if self.generics[g].arity == arity {
                return g;
            }
        }
        self.generics.push(Generic {
            name,
            arity,
            methods: Vec::new(),
            cache: HashMap::new(),
        });
        let g = self.generics.len() - 1;
        self.named.insert(name.0, g);
        g
    }

    /// Adds a method, or replaces the one for the same classes. Emptying the
    /// cache is what makes the next call look again.
    pub fn add_method(&mut self, g: usize, classes: Vec<Word>, function: Word) {
        let generic = &mut self.generics[g];
        generic.cache.clear();
        match generic.methods.iter_mut().find(|m| m.classes == classes) {
            Some(method) => method.function = function,
            None => generic.methods.push(Method { classes, function }),
        }
    }

    /// The class a value is, as `type/class` names it.
    pub fn class_name(&self, heap: &Heap, w: Word) -> Word {
        if heap.kind(w) == Some(Kind::Record) {
            return self.versions[heap.car(w).as_int().expect("a version") as usize].name;
        }
        let n = &self.names;
        match w.tag() {
            Tag::Int(_) => n.num,
            Tag::Ref => match heap.kind(w) {
                Some(Kind::Pair) => n.cons,
                Some(Kind::Closure) => n.lambda,
                Some(Kind::Float) => n.num,
                Some(Kind::Str) => n.str,
                Some(Kind::Dict) => n.dict,
                Some(Kind::Cont) => n.continuation,
                _ => n.any,
            },
            Tag::Symbol(_) => n.sym,
            Tag::Builtin(_) => n.builtin,
            Tag::Class(_) => n.class,
            Tag::Generic(_) => n.generic,
            Tag::Address(_) => n.address,
            _ if w == Word::NIL => n.nil,
            _ if w == Word::TRUE || w == Word::FALSE => n.bool,
            _ => n.any,
        }
    }

    /// The classes a value is, nearest first, ending in `any`: what a method
    /// for a class of it is matched against.
    fn ancestors(&self, heap: &Heap, w: Word) -> Vec<Word> {
        let n = &self.names;
        if heap.kind(w) == Some(Kind::Record) {
            let v = heap.car(w).as_int().expect("a version") as usize;
            let mut chain = self.versions[v].ancestors.clone();
            chain.extend([n.record, n.any]);
            return chain;
        }
        let name = self.class_name(heap, w);
        let group = if name == n.cons || name == n.nil {
            Some(n.list)
        } else if [n.lambda, n.builtin, n.generic, n.class].contains(&name) {
            Some(n.function)
        } else {
            None
        };
        let mut chain = vec![name];
        chain.extend(group);
        chain.push(n.any);
        chain
    }

    /// The key a value's class has in a generic function's cache: the version
    /// of a record, and the name of anything else.
    fn key(&self, heap: &Heap, w: Word) -> u32 {
        if heap.kind(w) == Some(Kind::Record) {
            return heap.car(w).as_int().expect("a version") as u32;
        }
        match self.class_name(heap, w).tag() {
            Tag::Symbol(id) => BUILTIN_KEY | id,
            _ => unreachable!("a class is a name"),
        }
    }

    /// The methods of generic `g` that apply to `args` (its first arity of
    /// them), as a list, most specific first. A method is more specific when
    /// its class is nearer for the first argument, and then the second, and
    /// so on (CLOS's rule; records-layer-3).
    pub fn applicable(&mut self, heap: &mut Heap, g: usize, args: &[Word]) -> Word {
        let n = self.generics[g].arity;
        let keys: Vec<u32> = args[..n].iter().map(|&a| self.key(heap, a)).collect();
        if let Some(&list) = self.generics[g].cache.get(&keys) {
            return list;
        }
        let chains: Vec<Vec<Word>> = args[..n].iter().map(|&a| self.ancestors(heap, a)).collect();
        let generic = &self.generics[g];
        let mut found: Vec<(Vec<usize>, usize)> = Vec::new();
        for (i, method) in generic.methods.iter().enumerate() {
            let distances: Option<Vec<usize>> = method
                .classes
                .iter()
                .zip(&chains)
                .map(|(class, chain)| chain.iter().position(|c| c == class))
                .collect();
            if let Some(distances) = distances {
                found.push((distances, i));
            }
        }
        found.sort();
        let mut list = Word::NIL;
        for &(_, i) in found.iter().rev() {
            list = heap.cons(generic.methods[i].function, list);
        }
        self.generics[g].cache.insert(keys, list);
        list
    }

    /// Everything the tables hold, for the collector: names, slots, classes
    /// and methods' functions, and the lists in the caches.
    pub fn roots(&self) -> impl Iterator<Item = Word> + '_ {
        let versions = self.versions.iter().flat_map(|v| {
            v.slots
                .iter()
                .chain(&v.ancestors)
                .copied()
                .chain(std::iter::once(v.name))
        });
        let generics = self.generics.iter().flat_map(|g| {
            std::iter::once(g.name)
                .chain(
                    g.methods
                        .iter()
                        .flat_map(|m| m.classes.iter().copied().chain([m.function])),
                )
                .chain(g.cache.values().copied())
        });
        versions.chain(generics)
    }
}
