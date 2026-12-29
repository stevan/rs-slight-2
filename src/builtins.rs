//! What can't be written in slight, or shouldn't be.

use crate::machine::{Fault, Machine};
use crate::printer;
use crate::word::{Tag, Word, INT_MAX, INT_MIN};

pub struct Builtin {
    pub name: &'static str,
    /// How it prints, which is how the first rs-slight prints it.
    pub long: &'static str,
    /// `None` takes any number.
    pub arity: Option<usize>,
    /// No effect but its value, so the machine may run it early.
    pub pure: bool,
    /// `UNBOUND`, which is no value, says it has set the machine's
    /// registers itself.
    pub run: fn(&mut Machine, &[Word]) -> Result<Word, Fault>,
}

macro_rules! builtins {
    ($($name:literal $long:literal $arity:expr, $pure:literal, $run:expr;)*) => {
        pub const BUILTINS: &[Builtin] = &[
            $(Builtin { name: $name, long: $long, arity: $arity, pure: $pure, run: $run }),*
        ];
    };
}

builtins! {
    "+" "math/+" Some(2), true, |m, a| arithmetic(m, a, |x, y| x + y, |x, y| x + y);
    "-" "math/-" Some(2), true, |m, a| arithmetic(m, a, |x, y| x - y, |x, y| x - y);
    "*" "math/*" Some(2), true, |m, a| arithmetic(m, a, |x, y| x * y, |x, y| x * y);
    "%" "math/%" Some(2), true, remainder;
    "<" "cmp/<" Some(2), true, |m, a| compare(m, a, |o| o.is_lt());
    "<=" "cmp/<=" Some(2), true, |m, a| compare(m, a, |o| o.is_le());
    ">" "cmp/>" Some(2), true, |m, a| compare(m, a, |o| o.is_gt());
    "==" "cmp/==" Some(2), true, |m, a| compare(m, a, |o| o.is_eq());
    "not" "cmp/not" Some(1), true, |_, a| Ok(Word::boolean(!a[0].truthy()));
    "nil?" "type/nil?" Some(1), true, |_, a| Ok(Word::boolean(a[0] == Word::NIL));
    "eq?" "cmp/eq?" Some(2), true, |m, a| Ok(Word::boolean(equal(m, a[0], a[1])));
    "cons" "list/cons" Some(2), true, |m, a| Ok(m.heap.cons(a[0], a[1]));
    "car" "list/car" Some(1), true, |m, a| Ok(pair(m, a[0])?[0]);
    "cdr" "list/cdr" Some(1), true, |m, a| Ok(pair(m, a[0])?[1]);
    "cadr" "list/cadr" Some(1), true, |m, a| {
        let rest = pair(m, a[0])?[1];
        Ok(pair(m, rest)?[0])
    };
    "caddr" "list/caddr" Some(1), true, |m, a| {
        let rest = pair(m, a[0])?[1];
        let rest = pair(m, rest)?[1];
        Ok(pair(m, rest)?[0])
    };
    "handle" "ctl/handle" Some(2), false, |m, a| m.handle(a[0], a[1]).map(|()| Word::UNBOUND);
    "perform" "ctl/perform" Some(1), false, |m, a| m.perform(a[0]).map(|()| Word::UNBOUND);
    "resume" "ctl/resume" Some(2), false, |m, a| m.resume(a[0], a[1]).map(|()| Word::UNBOUND);
    "raise" "err/raise" Some(1), false, |_, a| Err(Fault::new("raised", a[0]));
    "proc/run" "proc/run" Some(1), false, |m, a| m.proc_run(a[0]);
    "proc/self" "proc/self" Some(0), false, |m, _| m.proc_self();
    "proc/send" "proc/send" Some(2), false, |m, a| m.proc_send(a[0], a[1]);
    "proc/recv" "proc/recv" Some(0), false, |m, _| m.proc_recv();
    "proc/join" "proc/join" Some(1), false, |m, a| m.proc_join(a[0]);
    "proc/detach" "proc/detach" Some(1), false, |m, a| m.proc_detach(a[0]);
    "proc/dead-letter" "proc/dead-letter" Some(1), false, |m, a| m.dead_letter(a[0]);
    // What `fork` is: the second is for one whose pid is thrown away.
    "%fork" "proc/spawn" Some(1), false, |m, a| m.proc_spawn(a[0], false);
    "%fork-detached" "proc/spawn" Some(1), false, |m, a| m.proc_spawn(a[0], true);
    "print" "io/print" None, false, print;
    "pprint" "io/pprint" Some(1), false, pprint;
    "concat" "str/concat" None, true, concat;
    "str/concat" "str/concat" None, true, concat;
    "str/join" "str/join" Some(2), true, join;
    // For the Prelude, whose list functions raise as their last act, so that
    // a value resumed with is the function's own.
    "%pair?" "list/pair?" Some(1), true, |m, a| Ok(Word::boolean(m.heap.is_pair(a[0])));
    "%not-a-list" "list/not-a-list" Some(1), false, |_, a| Err(Fault::new("not-a-list", a[0]));
    "%too-short" "list/too-short" Some(1), false, |_, a| Err(Fault::new("list-too-short", a[0]));
    "str/len" "str/len" Some(1), true, |m, a| str_len(m, a);
    "str/sub" "str/sub" Some(3), true, str_sub;
    "str/split" "str/split" Some(2), true, str_split;
    "str/index-of" "str/index-of" Some(2), true, str_index_of;
    "str/lc" "str/lc" Some(1), true, str_lc;
    "str/to-sym" "str/to-sym" Some(1), true, str_to_sym;
    // Two or three arguments, which a fixed arity can't say: see `format_num`.
    "str/format-num" "str/format-num" None, true, format_num;
    "dict/get" "dict/get" Some(3), true, dict_get;
    "dict/put" "dict/put" Some(3), true, dict_put;
    "dict/has?" "dict/has?" Some(2), true, dict_has;
    "dict/keys" "dict/keys" Some(1), true, dict_keys;
    // One or more: a dictionary, then any number of key and value pairs.
    "dict/with" "dict/with" None, true, dict_with;
    // Waits for a line, which holds every process while it does (plan step 4).
    "io/read-line" "io/read-line" Some(0), false, |m, _| read_line(m);
    "code/parse" "code/parse" Some(1), true, code_parse;
    // Classes and records (records.rs). A class is defined by the resolver's
    // forms, and `gen/next` is what `next-method` calls.
    "rec/define" "rec/define" Some(3), false, rec_define;
    "rec/get" "rec/get" Some(2), true, rec_get;
    // Any odd number of arguments past the record: a slot name and a value, each.
    "rec/with" "rec/with" None, true, rec_with;
    "rec/ancestors" "rec/ancestors" Some(1), true, rec_ancestors;
    "type/class" "type/class" Some(1), true, |m, a| Ok(m.records.class_name(&m.heap, a[0]));
    "gen/define" "gen/define" Some(2), false, gen_define;
    "gen/add" "gen/add" Some(3), false, gen_add;
    "gen/next" "gen/next" None, false, gen_next;
    "proc/ask" "proc/ask" Some(2), false, |m, a| m.proc_ask(a[0], a[1]);
    "proc/reply" "proc/reply" Some(2), false, |m, a| m.proc_reply(a[0], a[1]);
    "math/round" "math/round" Some(1), true, round;
}

fn number(m: &Machine, w: Word) -> Result<f64, Fault> {
    m.heap
        .as_number(w)
        .ok_or_else(|| Fault::new("not-a-number", w))
}

fn arithmetic(
    m: &mut Machine,
    a: &[Word],
    ints: fn(i64, i64) -> i64,
    floats: fn(f64, f64) -> f64,
) -> Result<Word, Fault> {
    if let (Some(x), Some(y)) = (a[0].as_int(), a[1].as_int()) {
        // Two 31-bit numbers can't overflow 64 bits, even multiplied.
        let n = ints(i64::from(x), i64::from(y));
        return Ok(if (INT_MIN..=INT_MAX).contains(&n) {
            Word::int(n as i32)
        } else {
            m.heap.float(n as f64, false)
        });
    }
    let (x, y) = (number(m, a[0])?, number(m, a[1])?);
    Ok(m.heap.number(floats(x, y), false))
}

fn remainder(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    if let (Some(x), Some(y)) = (a[0].as_int(), a[1].as_int()) {
        if y != 0 {
            // -2^30 % -1 is 0, and an i32 holds every other answer.
            return Ok(Word::int(x % y));
        }
    }
    let (x, y) = (number(m, a[0])?, number(m, a[1])?);
    Ok(m.heap.number(x % y, false))
}

/// Two numbers, two strings or two booleans.
fn compare(
    m: &mut Machine,
    a: &[Word],
    wanted: fn(std::cmp::Ordering) -> bool,
) -> Result<Word, Fault> {
    use crate::heap::Kind;
    let (x, y) = (a[0], a[1]);
    let boolean = |w| w == Word::TRUE || w == Word::FALSE;
    let order = if let (Some(x), Some(y)) = (x.as_int(), y.as_int()) {
        Some(x.cmp(&y))
    } else if let (Some(x), Some(y)) = (m.heap.as_number(x), m.heap.as_number(y)) {
        // NaN is in no order with anything: every comparison is false.
        match x.partial_cmp(&y) {
            Some(o) => Some(o),
            None => return Ok(Word::FALSE),
        }
    } else if m.heap.kind(x) == Some(Kind::Str) && m.heap.kind(y) == Some(Kind::Str) {
        Some(m.heap.text(x).cmp(m.heap.text(y)))
    } else if boolean(x) && boolean(y) {
        Some((x == Word::TRUE).cmp(&(y == Word::TRUE)))
    } else {
        None
    };
    match order {
        Some(o) => Ok(Word::boolean(wanted(o))),
        None => {
            let rest = m.heap.cons(y, Word::NIL);
            let both = m.heap.cons(x, rest);
            Err(Fault::new("not-comparable", both))
        }
    }
}

/// By structure, with a list of what's left to compare (D7).
pub fn equal(m: &Machine, x: Word, y: Word) -> bool {
    use crate::heap::Kind;
    let mut left = Vec::new();
    let (mut x, mut y) = (x, y);
    loop {
        if x != y {
            let kind = m.heap.kind(x);
            if kind.is_none() || kind != m.heap.kind(y) {
                // A float is never whole and small, so it equals no
                // integer.
                return false;
            }
            match kind {
                Some(Kind::Pair) => {
                    let ([a, b], [c, d]) = (m.heap.get(x), m.heap.get(y));
                    left.push((a, c));
                    (x, y) = (b, d);
                    continue;
                }
                Some(Kind::Str) if m.heap.text(x) == m.heap.text(y) => {}
                Some(Kind::Float) if m.heap.as_number(x) == m.heap.as_number(y) => {}
                // Records of one version, with values that are equal in turn.
                Some(Kind::Record) if m.heap.car(x) == m.heap.car(y) => {
                    (x, y) = (m.heap.cdr(x), m.heap.cdr(y));
                    continue;
                }
                // Two closures of one lambda over one environment.
                Some(Kind::Closure) if m.heap.get(x) == m.heap.get(y) => {}
                _ => return false,
            }
        }
        match left.pop() {
            Some(next) => (x, y) = next,
            None => return true,
        }
    }
}

fn pair(m: &Machine, w: Word) -> Result<[Word; 2], Fault> {
    if m.heap.is_pair(w) {
        Ok(m.heap.get(w))
    } else {
        Err(Fault::new("not-a-pair", w))
    }
}

fn too_long() -> Fault {
    Fault::new("too-long", Word::NIL)
}

fn line(m: &mut Machine, mut text: String) -> Result<Word, Fault> {
    text.push('\n');
    match m.out.write_all(text.as_bytes()) {
        Ok(()) => Ok(Word::NIL),
        Err(_) => Err(Fault::new("io", Word::NIL)),
    }
}

fn print(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let mut text = String::new();
    for &w in a {
        if !printer::display(&mut text, &m.heap, &m.syms, &m.records, w) {
            return Err(too_long());
        }
    }
    line(m, text)
}

fn pprint(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let mut text = String::new();
    if !printer::write(&mut text, &m.heap, &m.syms, &m.records, a[0]) {
        return Err(too_long());
    }
    line(m, text)
}

fn string(m: &mut Machine, text: &str) -> Result<Word, Fault> {
    if m.heap.text_fits(text.len()) {
        Ok(m.heap.string(text, false))
    } else {
        Err(too_long())
    }
}

fn concat(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let mut text = String::new();
    for &w in a {
        if !printer::display(&mut text, &m.heap, &m.syms, &m.records, w) {
            return Err(too_long());
        }
    }
    string(m, &text)
}

fn join(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    if m.heap.kind(a[0]) != Some(crate::heap::Kind::Str) {
        return Err(Fault::new("not-a-string", a[0]));
    }
    let mut text = String::new();
    let mut rest = a[1];
    while m.heap.is_pair(rest) {
        let [item, after] = m.heap.get(rest);
        if rest != a[1] {
            text.push_str(m.heap.text(a[0]));
        }
        if !printer::display(&mut text, &m.heap, &m.syms, &m.records, item) {
            return Err(too_long());
        }
        rest = after;
    }
    if rest != Word::NIL {
        return Err(Fault::new("not-a-list", a[1]));
    }
    string(m, &text)
}

/// The text of a string, or `not-a-string`.
fn text<'a>(m: &'a Machine, w: Word) -> Result<&'a str, Fault> {
    if m.heap.kind(w) == Some(crate::heap::Kind::Str) {
        Ok(m.heap.text(w))
    } else {
        Err(Fault::new("not-a-string", w))
    }
}

/// A position, a width or a count: a whole number from 0 up, or `not-an-index`.
fn index(m: &Machine, w: Word) -> Result<usize, Fault> {
    match m.heap.as_number(w) {
        Some(n) if n.fract() == 0.0 && (0.0..=INT_MAX as f64).contains(&n) => Ok(n as usize),
        _ => Err(Fault::new("not-an-index", w)),
    }
}

/// For a builtin whose arity isn't a single number, so the machine can't say.
fn arity_fault(name: &str) -> Fault {
    let i = BUILTINS
        .iter()
        .position(|b| b.name == name)
        .expect("a builtin of this name");
    Fault::new("arity", Word::builtin(i as u32))
}

/// Characters, not bytes: a position is a character's index.
fn str_len(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    Ok(Word::int(text(m, a[0])?.chars().count() as i32))
}

/// Clamped to the text; the bounds may come in either order.
fn str_sub(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let s = text(m, a[0])?;
    let (x, y) = (index(m, a[1])?, index(m, a[2])?);
    let (lo, hi) = (x.min(y), x.max(y));
    let at = |n: usize| s.char_indices().nth(n).map_or(s.len(), |(i, _)| i);
    let piece = s[at(lo)..at(hi)].to_string();
    string(m, &piece)
}

/// Empty text has no pieces at all, whatever the separator.
fn str_split(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let s = text(m, a[0])?.to_string();
    let sep = text(m, a[1])?.to_string();
    if s.is_empty() {
        return Ok(Word::NIL);
    }
    let pieces: Vec<String> = if sep.is_empty() {
        s.chars().map(String::from).collect()
    } else {
        s.split(sep.as_str()).map(String::from).collect()
    };
    let mut words = Vec::with_capacity(pieces.len());
    for piece in &pieces {
        words.push(string(m, piece)?);
    }
    Ok(words
        .into_iter()
        .rev()
        .fold(Word::NIL, |rest, w| m.heap.cons(w, rest)))
}

/// The character index of the first match, or -1.
fn str_index_of(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let (s, needle) = (text(m, a[0])?, text(m, a[1])?);
    Ok(Word::int(match s.find(needle) {
        Some(i) => s[..i].chars().count() as i32,
        None => -1,
    }))
}

fn str_lc(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let lower = text(m, a[0])?.to_lowercase();
    string(m, &lower)
}

/// The name is freed once nothing holds the symbol (D21).
fn str_to_sym(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let name = text(m, a[0])?.to_string();
    Ok(m.syms.intern_dynamic(&name))
}

/// `(str/format-num n width)`, padded on the left with the characters of
/// `pad` (a space by default), repeated as far as they go.
fn format_num(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    if !(2..=3).contains(&a.len()) {
        return Err(arity_fault("str/format-num"));
    }
    if m.heap.as_number(a[0]).is_none() {
        return Err(Fault::new("not-a-number", a[0]));
    }
    let width = index(m, a[1])?;
    let pad = match a.get(2) {
        Some(&w) => text(m, w)?.to_string(),
        None => " ".to_string(),
    };
    let mut digits = String::new();
    let _ = printer::display(&mut digits, &m.heap, &m.syms, &m.records, a[0]);
    let fill: String = pad
        .chars()
        .cycle()
        .take(width.saturating_sub(digits.chars().count()))
        .collect();
    string(m, &(fill + &digits))
}

/// A dictionary is `()`, or a node of a treap: each node's entry is
/// `(key . value)` and its children `(left . right)`. The order is the
/// keys' bits, and the priority is a bijection of those bits, so an update
/// rebuilds only the path to where it lands and shares the rest (D20).
fn dict_of(m: &Machine, w: Word) -> Result<Word, Fault> {
    if w == Word::NIL || m.heap.kind(w) == Some(crate::heap::Kind::Dict) {
        Ok(w)
    } else {
        Err(Fault::new("not-a-dict", w))
    }
}

/// An integer, a symbol or a boolean.
fn key(w: Word) -> Result<Word, Fault> {
    let symbol = matches!(w.tag(), crate::word::Tag::Symbol(_));
    if !w.is_ref() && (symbol || w.as_int().is_some() || w == Word::TRUE || w == Word::FALSE) {
        Ok(w)
    } else {
        Err(Fault::new("not-a-key", w))
    }
}

fn entry_key(m: &Machine, node: Word) -> Word {
    m.heap.car(m.heap.car(node))
}

fn children(m: &Machine, node: Word) -> (Word, Word) {
    let pair = m.heap.cdr(node);
    (m.heap.car(pair), m.heap.cdr(pair))
}

fn node(m: &mut Machine, entry: Word, left: Word, right: Word) -> Word {
    let children = m.heap.cons(left, right);
    m.heap.alloc(crate::heap::Kind::Dict, entry, children)
}

fn priority(key: Word) -> u32 {
    let mut x = key.0.wrapping_add(0x9e37_79b9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85eb_ca6b);
    x = (x ^ (x >> 13)).wrapping_mul(0xc2b2_ae35);
    x ^ (x >> 16)
}

fn lookup(m: &Machine, mut d: Word, key: Word) -> Option<Word> {
    while d != Word::NIL {
        let entry = m.heap.car(d);
        let k = m.heap.car(entry);
        if k == key {
            return Some(m.heap.cdr(entry));
        }
        let (left, right) = children(m, d);
        d = if key.0 < k.0 { left } else { right };
    }
    None
}

/// The nodes below `key` and the nodes above it. `key`'s own is dropped.
fn split(m: &mut Machine, d: Word, key: Word) -> (Word, Word) {
    if d == Word::NIL {
        return (Word::NIL, Word::NIL);
    }
    let entry = m.heap.car(d);
    let k = m.heap.car(entry);
    let (left, right) = children(m, d);
    if k == key {
        (left, right)
    } else if key.0 < k.0 {
        let (low, mid) = split(m, left, key);
        (low, node(m, entry, mid, right))
    } else {
        let (mid, high) = split(m, right, key);
        (node(m, entry, left, mid), high)
    }
}

/// Joins two dictionaries, every key of `a` below every key of `b`.
fn merge(m: &mut Machine, a: Word, b: Word) -> Word {
    if a == Word::NIL {
        return b;
    }
    if b == Word::NIL {
        return a;
    }
    if priority(entry_key(m, a)) > priority(entry_key(m, b)) {
        let (left, right) = children(m, a);
        let rest = merge(m, right, b);
        let entry = m.heap.car(a);
        node(m, entry, left, rest)
    } else {
        let (left, right) = children(m, b);
        let rest = merge(m, a, left);
        let entry = m.heap.car(b);
        node(m, entry, rest, right)
    }
}

fn insert(m: &mut Machine, d: Word, key: Word, value: Word) -> Word {
    let (low, high) = split(m, d, key);
    let entry = m.heap.cons(key, value);
    let single = node(m, entry, Word::NIL, Word::NIL);
    let joined = merge(m, low, single);
    merge(m, joined, high)
}

fn dict_get(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let d = dict_of(m, a[0])?;
    let k = key(a[1])?;
    Ok(lookup(m, d, k).unwrap_or(a[2]))
}

fn dict_put(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let d = dict_of(m, a[0])?;
    let k = key(a[1])?;
    Ok(insert(m, d, k, a[2]))
}

fn dict_has(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let d = dict_of(m, a[0])?;
    let k = key(a[1])?;
    Ok(Word::boolean(lookup(m, d, k).is_some()))
}

fn in_order(m: &Machine, d: Word, keys: &mut Vec<Word>) {
    if d == Word::NIL {
        return;
    }
    let (left, right) = children(m, d);
    in_order(m, left, keys);
    keys.push(entry_key(m, d));
    in_order(m, right, keys);
}

fn dict_keys(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let d = dict_of(m, a[0])?;
    let mut keys = Vec::new();
    in_order(m, d, &mut keys);
    Ok(keys
        .into_iter()
        .rev()
        .fold(Word::NIL, |rest, k| m.heap.cons(k, rest)))
}

/// `(dict/with d k v ...)`. An odd last argument is `no-match`, with it.
fn dict_with(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    if a.is_empty() {
        return Err(arity_fault("dict/with"));
    }
    let mut d = dict_of(m, a[0])?;
    let mut rest = &a[1..];
    while let [k, v, tail @ ..] = rest {
        let k = key(*k)?;
        d = insert(m, d, k, *v);
        rest = tail;
    }
    if let [odd] = rest {
        let left = m.heap.cons(*odd, Word::NIL);
        return Err(Fault::new("no-match", left));
    }
    Ok(d)
}

/// The next line of standard input without its end, or `()` at the end.
fn read_line(m: &mut Machine) -> Result<Word, Fault> {
    let mut line = String::new();
    match std::io::stdin().read_line(&mut line) {
        Ok(0) => Ok(Word::NIL),
        Ok(_) => {
            if line.ends_with('\n') {
                line.pop();
                if line.ends_with('\r') {
                    line.pop();
                }
            }
            string(m, &line)
        }
        Err(_) => Err(Fault::new("io", Word::NIL)),
    }
}

/// One form, read as data and not run. Text with no form is `()`.
fn code_parse(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let src = text(m, a[0])?.to_string();
    match crate::reader::Reader::dynamic(&src).read(&mut m.heap, &mut m.syms) {
        Ok(Some(w)) => Ok(w),
        Ok(None) => Ok(Word::NIL),
        Err(message) => {
            let detail = string(m, &message)?;
            Err(Fault::new("syntax", detail))
        }
    }
}

/// Half up, as the first rs-slight rounds: -2.5 is -2.
fn round(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let x = number(m, a[0])?;
    Ok(m.heap.number((x + 0.5).floor(), false))
}

/// The record a value is, as its version: a record that is not one is an error.
fn record_version(m: &Machine, w: Word) -> Result<usize, Fault> {
    if m.heap.kind(w) == Some(crate::heap::Kind::Record) {
        Ok(m.heap.car(w).as_int().expect("a version") as usize)
    } else {
        Err(Fault::new("not-a-record", w))
    }
}

/// The position of a slot in a record's values.
fn record_slot(m: &Machine, record: Word, name: Word) -> Result<usize, Fault> {
    let version = record_version(m, record)?;
    m.records
        .slot_index(version, name)
        .ok_or_else(|| Fault::new("no-slot", name))
}

/// The elements of a proper list, in order.
fn list_items(m: &Machine, w: Word) -> Result<Vec<Word>, Fault> {
    let mut items = Vec::new();
    let mut at = w;
    while m.heap.is_pair(at) {
        let [item, rest] = m.heap.get(at);
        items.push(item);
        at = rest;
    }
    if at == Word::NIL {
        Ok(items)
    } else {
        Err(Fault::new("not-a-list", w))
    }
}

fn symbol(w: Word) -> Result<Word, Fault> {
    match w.tag() {
        Tag::Symbol(_) => Ok(w),
        _ => Err(Fault::new("not-a-symbol", w)),
    }
}

/// `(rec/define name parent slots)`: the class, a version of the name.
fn rec_define(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let name = symbol(a[0])?;
    let parent = if a[1] == Word::NIL {
        None
    } else {
        let parent = symbol(a[1])?;
        Some(m.records.latest(parent).ok_or_else(|| Fault::new("not-a-class", parent))?)
    };
    let own = list_items(m, a[2])?;
    for &slot in &own {
        symbol(slot)?;
    }
    let mut all = match parent {
        Some(p) => m.records.versions[p].slots.clone(),
        None => Vec::new(),
    };
    for &slot in &own {
        if all.contains(&slot) {
            return Err(Fault::new("duplicate-slot", slot));
        }
        all.push(slot);
    }
    let version = m.records.define_class(name, parent, &own);
    Ok(Word::class(version as u32))
}

/// `(rec/get record slot)`.
fn rec_get(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let index = record_slot(m, a[0], a[1])?;
    let mut at = m.heap.cdr(a[0]);
    for _ in 0..index {
        at = m.heap.cdr(at);
    }
    Ok(m.heap.car(at))
}

/// `(rec/with record slot value ...)`: another record, which shares the
/// values after the last one that changed.
fn rec_with(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    if a.len() < 3 || a.len().is_multiple_of(2) {
        return Err(arity_fault("rec/with"));
    }
    record_version(m, a[0])?;
    let mut old = Vec::new();
    let mut cells = Vec::new();
    let mut at = m.heap.cdr(a[0]);
    while m.heap.is_pair(at) {
        cells.push(at);
        old.push(m.heap.car(at));
        at = m.heap.cdr(at);
    }
    let mut new = old.clone();
    for pair in a[1..].chunks(2) {
        let index = record_slot(m, a[0], pair[0])?;
        new[index] = pair[1];
    }
    let Some(last) = (0..new.len()).rev().find(|&i| new[i] != old[i]) else {
        return Ok(a[0]);
    };
    let mut rest = cells.get(last + 1).copied().unwrap_or(Word::NIL);
    for i in (0..=last).rev() {
        rest = m.heap.cons(new[i], rest);
    }
    Ok(m.heap.alloc(crate::heap::Kind::Record, m.heap.car(a[0]), rest))
}

/// `(rec/ancestors record)`: the classes it is, nearest first.
fn rec_ancestors(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let version = record_version(m, a[0])?;
    let names = &m.records.names;
    let mut chain = m.records.versions[version].ancestors.clone();
    chain.extend([names.record, names.any]);
    Ok(chain.iter().rev().fold(Word::NIL, |rest, &x| m.heap.cons(x, rest)))
}

/// `(gen/define name n)`: a generic function that chooses by `n` arguments.
fn gen_define(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let name = symbol(a[0])?;
    let arity = match a[1].as_int() {
        Some(n @ 1..=4) => n as usize,
        _ => return Err(Fault::new("generic-arity", a[1])),
    };
    Ok(Word::generic(m.records.define_generic(name, arity) as u32))
}

/// `(gen/add generic (class ...) function)`: a method for those classes.
fn gen_add(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let Tag::Generic(g) = a[0].tag() else {
        return Err(Fault::new("not-a-generic", a[0]));
    };
    let classes = list_items(m, a[1])?;
    if classes.len() != m.records.generics[g as usize].arity {
        return Err(Fault::new("wrong-number-of-classes", a[1]));
    }
    for &class in &classes {
        symbol(class)?;
        if !m.records.is_class_name(class) {
            return Err(Fault::new("not-a-class", class));
        }
    }
    m.records.add_method(g as usize, classes, a[2]);
    Ok(a[0])
}

/// `(gen/next next argument ...)`: what `next-method` calls.
fn gen_next(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    if a.is_empty() {
        return Err(arity_fault("gen/next"));
    }
    m.next_method(a[0], &a[1..])
}
