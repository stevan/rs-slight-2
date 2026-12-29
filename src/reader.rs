//! Text to data, one top-level form at a time. A loop with a stack of its
//! own, since data nests as deep as it likes (D7).

use crate::heap::Heap;
use crate::symbols::Symbols;
use crate::word::Word;

enum Open {
    List(Vec<Word>),
    Quote,
}

pub struct Reader<'a> {
    src: &'a str,
    pos: usize,
    /// Names it reads are made while running, and may be freed (D21).
    dynamic: bool,
}

fn delimits(c: char) -> bool {
    c.is_whitespace() || matches!(c, '(' | ')' | '\'' | '"' | ';')
}

fn is_number(s: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let s = s.strip_prefix('-').unwrap_or(s);
    match s.split_once('.') {
        Some((whole, part)) => digits(whole) && digits(part),
        None => digits(s),
    }
}

impl<'a> Reader<'a> {
    /// For the program's own text, whose names are pinned.
    pub fn new(src: &'a str) -> Reader<'a> {
        Reader { src, pos: 0, dynamic: false }
    }

    /// For text read while running, whose names may be freed.
    pub fn dynamic(src: &'a str) -> Reader<'a> {
        Reader { src, pos: 0, dynamic: true }
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn skip_blank(&mut self) {
        while let Some(c) = self.peek() {
            if c == ';' {
                while !matches!(self.next(), None | Some('\n')) {}
            } else if c.is_whitespace() {
                self.next();
            } else {
                break;
            }
        }
    }

    fn string(&mut self) -> Result<String, String> {
        let mut s = String::new();
        loop {
            match self.next() {
                Some('"') => return Ok(s),
                Some('\\') => match self.next() {
                    Some('n') => s.push('\n'),
                    Some('t') => s.push('\t'),
                    Some('r') => s.push('\r'),
                    Some('e') => s.push('\x1b'),
                    Some(c) => s.push(c),
                    None => break,
                },
                Some(c) => s.push(c),
                None => break,
            }
        }
        Err("unterminated string".into())
    }

    /// The next form, or `None` at the end of the text.
    pub fn read(&mut self, heap: &mut Heap, syms: &mut Symbols) -> Result<Option<Word>, String> {
        let mut open: Vec<Open> = Vec::new();
        // Under a `'`, `:x` is just the symbol.
        let mut quotes = 0;
        loop {
            self.skip_blank();
            let at = self.pos;
            let Some(c) = self.next() else {
                return match open.last() {
                    None => Ok(None),
                    Some(Open::List(_)) => Err("unclosed '('".into()),
                    Some(Open::Quote) => Err("unexpected end of input".into()),
                };
            };
            let mut datum = match c {
                '(' => {
                    open.push(Open::List(Vec::new()));
                    continue;
                }
                '\'' => {
                    open.push(Open::Quote);
                    quotes += 1;
                    continue;
                }
                ')' => match open.pop() {
                    Some(Open::List(items)) => items
                        .iter()
                        .rev()
                        .fold(Word::NIL, |rest, &x| heap.cons(x, rest)),
                    _ => return Err(format!("unexpected ')' at byte {at}")),
                },
                '"' => {
                    let s = self.string()?;
                    if !heap.text_fits(s.len()) {
                        return Err("string too long".into());
                    }
                    heap.string(&s, false)
                }
                _ => {
                    while self.peek().is_some_and(|c| !delimits(c)) {
                        self.next();
                    }
                    let token = &self.src[at..self.pos];
                    match token {
                        "#t" | "#true" => Word::TRUE,
                        "#f" | "#false" => Word::FALSE,
                        ":" => return Err(format!("expected a name at byte {}", self.pos)),
                        // `:name` is `'name`, and just the name under one.
                        _ => match token.strip_prefix(':') {
                            Some(name) => {
                                let datum = atom(heap, syms, name, self.dynamic);
                                if quotes > 0 {
                                    datum
                                } else {
                                    quoted(heap, syms, datum, self.dynamic)
                                }
                            }
                            None => atom(heap, syms, token, self.dynamic),
                        },
                    }
                }
            };
            loop {
                match open.last_mut() {
                    Some(Open::Quote) => {
                        open.pop();
                        quotes -= 1;
                        datum = quoted(heap, syms, datum, self.dynamic);
                    }
                    Some(Open::List(items)) => {
                        items.push(datum);
                        break;
                    }
                    None => return Ok(Some(datum)),
                }
            }
        }
    }
}

fn atom(heap: &mut Heap, syms: &mut Symbols, token: &str, dynamic: bool) -> Word {
    if is_number(token) {
        heap.number(token.parse().expect("checked by is_number"), false)
    } else {
        syms.intern_as(token, dynamic)
    }
}

fn quoted(heap: &mut Heap, syms: &mut Symbols, datum: Word, dynamic: bool) -> Word {
    let rest = heap.cons(datum, Word::NIL);
    let quote = syms.intern_as("quote", dynamic);
    heap.cons(quote, rest)
}
