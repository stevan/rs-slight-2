//! What can't be written in slight, or shouldn't be.

use crate::machine::{Fault, Machine};
use crate::printer;
use crate::word::{Word, INT_MAX, INT_MIN};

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
        if !printer::display(&mut text, &m.heap, &m.syms, w) {
            return Err(too_long());
        }
    }
    line(m, text)
}

fn pprint(m: &mut Machine, a: &[Word]) -> Result<Word, Fault> {
    let mut text = String::new();
    if !printer::write(&mut text, &m.heap, &m.syms, a[0]) {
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
        if !printer::display(&mut text, &m.heap, &m.syms, w) {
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
        if !printer::display(&mut text, &m.heap, &m.syms, item) {
            return Err(too_long());
        }
        rest = after;
    }
    if rest != Word::NIL {
        return Err(Fault::new("not-a-list", a[1]));
    }
    string(m, &text)
}
