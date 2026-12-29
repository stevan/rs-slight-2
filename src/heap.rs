//! The heap is one array of cells: two words, and a byte of metadata beside
//! it. Strings keep their bytes in a text arena. Mark and sweep, run only
//! between machine steps; frames are freed as soon as they're popped.

use crate::word::{Tag, Word};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Kind {
    Free,
    Pair,
    Closure,
    Float,
    Str,
    /// A frame's second and later fields.
    Frame,
    // The first cell of a frame says what the frame is.
    If,
    Seq,
    Let,
    Define,
    Call,
    Match,
    /// The first cell of a segment on the meta-stack: its handler.
    Prompt,
    /// A continuation: its handler and frames. Not a frame.
    Cont,
    /// A node of a dictionary, which is `()` when empty: the entry is
    /// `(key . value)`, and the children `(left . right)`.
    Dict,
    /// A record: the number of its class's version, then the list of its
    /// values (records.rs).
    Record,
}

const KINDS: [Kind; 16] = [
    Kind::Free,
    Kind::Pair,
    Kind::Closure,
    Kind::Float,
    Kind::Str,
    Kind::Frame,
    Kind::If,
    Kind::Seq,
    Kind::Let,
    Kind::Define,
    Kind::Call,
    Kind::Match,
    Kind::Prompt,
    Kind::Cont,
    Kind::Dict,
    Kind::Record,
];

const KIND: u8 = 0x0f;
const MARK: u8 = 0x80;
/// Code: the collector neither frees nor scans it.
const PERMANENT: u8 = 0x40;

const NONE: u32 = u32::MAX;
const START_CELLS: usize = 6144;
const BLOCK: usize = 256;
const RESERVE: usize = 32;
/// Past this the program is stopped (D9); 1.2 GB of cells.
const MAX_CELLS: usize = 1 << 27;
/// The longest string there can be, in bytes (D9).
pub const MAX_TEXT: usize = 1 << 28;
const TEXT_BURST: usize = 64 * 1024;
const HEADER: usize = 4;

pub struct Heap {
    cells: Vec<[Word; 2]>,
    meta: Vec<u8>,
    free: u32,
    free_count: usize,
    text: Vec<u8>,
    text_limit: usize,
    perm_next: usize,
    perm_end: usize,
    /// What a step starts with at least this many free cells.
    reserve: usize,
    free_at_step: usize,
    added_in_step: usize,
    collect_due: bool,
    mark_stack: Vec<Word>,
    /// Bit n: symbol n is in something the last collection reached (D21).
    live_symbols: Vec<u64>,
    /// Bit n: address n is, as symbols are (D25).
    live_addresses: Vec<u64>,
}

impl Default for Heap {
    fn default() -> Self {
        Self::new()
    }
}

impl Heap {
    pub fn new() -> Heap {
        let mut heap = Heap {
            cells: Vec::new(),
            meta: Vec::new(),
            free: NONE,
            free_count: 0,
            text: Vec::new(),
            text_limit: TEXT_BURST,
            perm_next: 0,
            perm_end: 0,
            reserve: RESERVE,
            free_at_step: 0,
            added_in_step: 0,
            collect_due: false,
            mark_stack: Vec::new(),
            live_symbols: Vec::new(),
            live_addresses: Vec::new(),
        };
        heap.grow(START_CELLS);
        heap
    }

    /// The bytes the heap holds: cells and text.
    pub fn bytes(&self) -> usize {
        self.cells.len() * 9 + self.text.capacity()
    }

    pub fn exhausted(&self) -> bool {
        self.cells.len() > MAX_CELLS
    }

    fn grow(&mut self, n: usize) {
        let old = self.cells.len();
        self.cells.reserve_exact(n);
        self.meta.reserve_exact(n);
        self.cells.resize(old + n, [Word::NIL; 2]);
        self.meta.resize(old + n, Kind::Free as u8);
        for i in (old..old + n).rev() {
            self.cells[i][1] = Word(self.free);
            self.free = i as u32;
        }
        self.free_count += n;
    }

    pub fn alloc(&mut self, kind: Kind, a: Word, b: Word) -> Word {
        if self.free == NONE {
            // A step bigger than what was free: grow by what it turns out
            // to need, and collect before the next one.
            let add = self.added_in_step.max(BLOCK);
            self.grow(add);
            self.added_in_step += add;
            self.collect_due = true;
        }
        let i = self.free as usize;
        self.free = self.cells[i][1].0;
        self.free_count -= 1;
        self.cells[i] = [a, b];
        self.meta[i] = kind as u8;
        Word::reference(i)
    }

    pub fn cons(&mut self, a: Word, b: Word) -> Word {
        self.alloc(Kind::Pair, a, b)
    }

    /// A cell for code, from a block of them.
    pub fn alloc_permanent(&mut self, kind: Kind, a: Word, b: Word) -> Word {
        if self.perm_next == self.perm_end {
            let start = self.cells.len();
            self.cells.resize(start + BLOCK, [Word::NIL; 2]);
            self.meta.resize(start + BLOCK, PERMANENT | Kind::Free as u8);
            self.perm_next = start;
            self.perm_end = start + BLOCK;
        }
        let i = self.perm_next;
        self.perm_next += 1;
        self.cells[i] = [a, b];
        self.meta[i] = PERMANENT | kind as u8;
        Word::reference(i)
    }

    /// Only for a cell that exactly one thing refers to.
    pub fn free(&mut self, w: Word) {
        let i = w.index();
        self.meta[i] = Kind::Free as u8;
        self.cells[i][1] = Word(self.free);
        self.free = i as u32;
        self.free_count += 1;
    }

    pub fn kind(&self, w: Word) -> Option<Kind> {
        w.is_ref()
            .then(|| KINDS[(self.meta[w.index()] & KIND) as usize])
    }

    pub fn is_pair(&self, w: Word) -> bool {
        self.kind(w) == Some(Kind::Pair)
    }

    /// Both words of a cell.
    pub fn get(&self, w: Word) -> [Word; 2] {
        self.cells[w.index()]
    }

    pub fn car(&self, w: Word) -> Word {
        self.cells[w.index()][0]
    }

    pub fn cdr(&self, w: Word) -> Word {
        self.cells[w.index()][1]
    }

    pub fn set_car(&mut self, w: Word, value: Word) {
        self.cells[w.index()][0] = value;
    }

    pub fn set_cdr(&mut self, w: Word, value: Word) {
        self.cells[w.index()][1] = value;
    }

    pub fn float(&mut self, x: f64, permanent: bool) -> Word {
        let bits = x.to_bits();
        let (lo, hi) = (Word(bits as u32), Word((bits >> 32) as u32));
        if permanent {
            self.alloc_permanent(Kind::Float, lo, hi)
        } else {
            self.alloc(Kind::Float, lo, hi)
        }
    }

    /// The one way to make a number: whole and small is an integer.
    pub fn number(&mut self, x: f64, permanent: bool) -> Word {
        use crate::word::{INT_MAX, INT_MIN};
        if x.fract() == 0.0 && x >= INT_MIN as f64 && x <= INT_MAX as f64 {
            Word::int(x as i32)
        } else {
            self.float(x, permanent)
        }
    }

    pub fn as_number(&self, w: Word) -> Option<f64> {
        if let Some(n) = w.as_int() {
            Some(f64::from(n))
        } else if self.kind(w) == Some(Kind::Float) {
            let [lo, hi] = self.get(w);
            Some(f64::from_bits(u64::from(lo.0) | (u64::from(hi.0) << 32)))
        } else {
            None
        }
    }

    /// The caller has checked the length against `MAX_TEXT`.
    pub fn string(&mut self, s: &str, permanent: bool) -> Word {
        let offset = Word((self.text.len() + HEADER) as u32);
        let len = Word(s.len() as u32);
        let w = if permanent {
            self.alloc_permanent(Kind::Str, offset, len)
        } else {
            self.alloc(Kind::Str, offset, len)
        };
        self.text
            .extend_from_slice(&(w.index() as u32).to_le_bytes());
        self.text.extend_from_slice(s.as_bytes());
        if self.text.len() > self.text_limit {
            self.collect_due = true;
        }
        w
    }

    /// Whether another string of `len` bytes may be made.
    pub fn text_fits(&self, len: usize) -> bool {
        len <= MAX_TEXT && self.text.len() <= MAX_TEXT * 2
    }

    pub fn text(&self, w: Word) -> &str {
        let [offset, len] = self.get(w);
        let (start, len) = (offset.0 as usize, len.0 as usize);
        std::str::from_utf8(&self.text[start..start + len]).expect("strings are UTF-8")
    }

    /// Called before every step; true if the heap wants collecting.
    pub fn begin_step(&mut self) -> bool {
        if self.added_in_step > 0 {
            self.reserve = self.reserve.max(self.free_at_step + self.added_in_step);
            self.added_in_step = 0;
        }
        self.free_at_step = self.free_count;
        self.collect_due || self.free_count < self.reserve
    }

    /// Loading code is not a step, and says nothing about how big one is.
    pub fn end_load(&mut self) {
        self.added_in_step = 0;
    }

    /// Notes a symbol or an address that a word is, so the collector can free
    /// the names and addresses nothing reached. Words that aren't references
    /// are only ever these or a number, a boolean or a builtin.
    fn reach_word(&mut self, w: Word) {
        match w.tag() {
            Tag::Symbol(id) => set_bit(&mut self.live_symbols, id),
            Tag::Address(id) => set_bit(&mut self.live_addresses, id),
            _ => {}
        }
    }

    /// Whether the last collection reached the symbol with this id.
    pub fn symbol_live(&self, id: u32) -> bool {
        is_set(&self.live_symbols, id)
    }

    /// Whether the last collection reached the address with this number.
    pub fn address_live(&self, id: u32) -> bool {
        is_set(&self.live_addresses, id)
    }

    fn mark(&mut self, root: Word) {
        self.mark_stack.push(root);
        while let Some(mut w) = self.mark_stack.pop() {
            // Follow the second word here and queue the first, so that
            // long chains need almost no stack.
            loop {
                if !w.is_ref() {
                    self.reach_word(w);
                    break;
                }
                let i = w.index();
                let meta = self.meta[i];
                if meta & (MARK | PERMANENT) != 0 {
                    break;
                }
                self.meta[i] = meta | MARK;
                let kind = KINDS[(meta & KIND) as usize];
                // A float's and a string's words are numbers and offsets.
                if kind == Kind::Float || kind == Kind::Str {
                    break;
                }
                let [a, b] = self.cells[i];
                if a.is_ref() {
                    self.mark_stack.push(a);
                } else {
                    self.reach_word(a);
                }
                w = b;
            }
        }
    }

    fn compact_text(&mut self) {
        let (mut from, mut to) = (0, 0);
        while from < self.text.len() {
            let mut header = [0; HEADER];
            header.copy_from_slice(&self.text[from..from + HEADER]);
            let owner = u32::from_le_bytes(header) as usize;
            let size = HEADER + self.cells[owner][1].0 as usize;
            if self.meta[owner] & (MARK | PERMANENT) != 0 {
                self.text.copy_within(from..from + size, to);
                self.cells[owner][0] = Word((to + HEADER) as u32);
                to += size;
            }
            from += size;
        }
        self.text.truncate(to);
    }

    pub fn collect(&mut self, roots: impl Iterator<Item = Word>) {
        self.live_symbols.clear();
        self.live_addresses.clear();
        for root in roots {
            self.mark(root);
        }
        self.compact_text();
        self.free = NONE;
        self.free_count = 0;
        for i in (0..self.cells.len()).rev() {
            let meta = self.meta[i];
            if meta & PERMANENT != 0 {
                continue;
            }
            if meta & MARK != 0 {
                self.meta[i] = meta & !MARK;
            } else {
                self.meta[i] = Kind::Free as u8;
                self.cells[i][1] = Word(self.free);
                self.free = i as u32;
                self.free_count += 1;
            }
        }
        if self.free_count < self.cells.len() / 4 || self.free_count < 2 * self.reserve {
            self.grow(self.cells.len() / 2);
        }
        self.text_limit = TEXT_BURST.max(2 * self.text.len());
        self.collect_due = false;
        self.free_at_step = self.free_count;
    }
}

fn set_bit(bits: &mut Vec<u64>, id: u32) {
    let word = id as usize / 64;
    if bits.len() <= word {
        bits.resize(word + 1, 0);
    }
    bits[word] |= 1 << (id % 64);
}

fn is_set(bits: &[u64], id: u32) -> bool {
    bits.get(id as usize / 64)
        .is_some_and(|bits| bits & (1 << (id % 64)) != 0)
}
