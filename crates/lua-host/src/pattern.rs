//! Lua's string patterns (manual of 5.3, section 6.4.1), matched by our own code: the library's own matcher runs inside
//! one instruction and can be made to go on for hours, where this one counts its steps against the script's allowance.

/// The most captures a pattern may have, as in Lua.
const CAPTURES: usize = 32;
/// How deep one match may call itself, as in Lua (`MAXCCALLS`).
const DEPTH: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capture {
    /// From, to.
    Text(usize, usize),
    /// `()`: a place, counted from one.
    Place(usize),
    /// Begun and not ended, `(a`: only an error where it is asked for.
    Open,
}

#[derive(Clone, Copy, PartialEq)]
enum Length {
    Open,
    Place,
    Closed(usize),
}

struct Matcher<'a> {
    text: &'a [u8],
    pattern: &'a [u8],
    captures: Vec<(usize, Length)>,
    depth: usize,
    steps: &'a mut dyn FnMut(u64) -> Result<(), String>,
}

type Found<T> = Result<Option<T>, String>;

/// A character against the class letter `class` (`%a` and so on).
fn in_class(c: u8, class: u8) -> bool {
    let is = match class.to_ascii_lowercase() {
        b'a' => c.is_ascii_alphabetic(),
        b'c' => c.is_ascii_control(),
        b'd' => c.is_ascii_digit(),
        b'g' => c.is_ascii_graphic(),
        b'l' => c.is_ascii_lowercase(),
        b'p' => c.is_ascii_punctuation(),
        b's' => c.is_ascii_whitespace() || c == 0x0b,
        b'u' => c.is_ascii_uppercase(),
        b'w' => c.is_ascii_alphanumeric(),
        b'x' => c.is_ascii_hexdigit(),
        b'z' => c == 0,
        _ => return class == c,
    };
    is != class.is_ascii_uppercase()
}

impl Matcher<'_> {
    /// Where the single character class that begins at `p` ends.
    fn class_end(&self, p: usize) -> Result<usize, String> {
        let mut at = p + 1;
        match self.pattern[p] {
            b'%' => {
                if at >= self.pattern.len() {
                    return Err("malformed pattern (ends with '%')".into());
                }
                Ok(at + 1)
            }
            b'[' => {
                if self.pattern.get(at) == Some(&b'^') {
                    at += 1;
                }
                loop {
                    // The first `]` stands for itself.
                    let c = self.pattern.get(at);
                    let c = c.ok_or("malformed pattern (missing ']')")?;
                    at += if *c == b'%' { 2 } else { 1 };
                    match self.pattern.get(at) {
                        Some(b']') => return Ok(at + 1),
                        Some(_) => {}
                        None => return Err("malformed pattern (missing ']')".into()),
                    }
                }
            }
            _ => Ok(at),
        }
    }

    /// `c` against the set between `[` at `p` and `]` at `end`.
    fn in_set(&self, c: u8, p: usize, end: usize) -> bool {
        let not = self.pattern.get(p + 1) == Some(&b'^');
        let mut at = p + 1 + usize::from(not);
        while at < end {
            let of = self.pattern[at];
            if of == b'%' {
                if in_class(c, self.pattern[at + 1]) {
                    return !not;
                }
                at += 2;
            } else if self.pattern.get(at + 1) == Some(&b'-') && at + 2 < end {
                if (of..=self.pattern[at + 2]).contains(&c) {
                    return !not;
                }
                at += 3;
            } else {
                if of == c {
                    return !not;
                }
                at += 1;
            }
        }
        not
    }

    fn single(&self, s: usize, p: usize, end: usize) -> bool {
        let Some(&c) = self.text.get(s) else {
            return false;
        };
        match self.pattern[p] {
            b'.' => true,
            b'%' => in_class(c, self.pattern[p + 1]),
            b'[' => self.in_set(c, p, end - 1),
            other => other == c,
        }
    }

    fn run(&mut self, s: usize, p: usize) -> Found<usize> {
        self.depth += 1;
        if self.depth > DEPTH {
            return Err("pattern too complex".into());
        }
        let result = self.run_from(s, p);
        self.depth -= 1;
        result
    }

    fn run_from(&mut self, mut s: usize, mut p: usize) -> Found<usize> {
        loop {
            (self.steps)(1)?;
            let Some(&head) = self.pattern.get(p) else {
                return Ok(Some(s));
            };
            let next = self.pattern.get(p + 1).copied();
            match (head, next) {
                (b'(', Some(b')')) => return self.open(s, p + 2, Length::Place),
                (b'(', _) => return self.open(s, p + 1, Length::Open),
                (b')', _) => {
                    let last = (self.captures.iter()).rposition(|c| c.1 == Length::Open);
                    let last = last.ok_or("invalid pattern capture")?;
                    self.captures[last].1 = Length::Closed(s - self.captures[last].0);
                    let end = self.run(s, p + 1)?;
                    if end.is_none() {
                        self.captures[last].1 = Length::Open;
                    }
                    return Ok(end);
                }
                (b'$', None) => return Ok((s == self.text.len()).then_some(s)),
                (b'%', Some(b'b')) => {
                    let (Some(&open), Some(&close)) =
                        (self.pattern.get(p + 2), self.pattern.get(p + 3))
                    else {
                        return Err("malformed pattern (missing arguments to '%b')".into());
                    };
                    match self.balance(s, open, close)? {
                        Some(end) => (s, p) = (end, p + 4),
                        None => return Ok(None),
                    }
                }
                (b'%', Some(b'f')) => {
                    p += 2;
                    if self.pattern.get(p) != Some(&b'[') {
                        return Err("missing '[' after '%f' in pattern".into());
                    }
                    let end = self.class_end(p)?;
                    let before = if s == 0 { 0 } else { self.text[s - 1] };
                    let here = self.text.get(s).copied().unwrap_or(0);
                    if self.in_set(before, p, end - 1) || !self.in_set(here, p, end - 1) {
                        return Ok(None);
                    }
                    p = end;
                }
                (b'%', Some(n)) if n.is_ascii_digit() => {
                    let which = usize::from(n).wrapping_sub(usize::from(b'1'));
                    let (from, len) = match self.captures.get(which) {
                        Some(&(from, Length::Closed(len))) => (from, len),
                        // A place has no text that could come again.
                        Some((_, Length::Place)) => return Ok(None),
                        _ => {
                            let n = which.wrapping_add(1);
                            return Err(format!("invalid capture index %{n} in pattern"));
                        }
                    };
                    (self.steps)(len as u64)?;
                    let text = self.text;
                    if text.get(s..s + len) != Some(&text[from..from + len]) {
                        return Ok(None);
                    }
                    (s, p) = (s + len, p + 2);
                }
                _ => {
                    let end = self.class_end(p)?;
                    match self.pattern.get(end) {
                        Some(b'?') => {
                            if self.single(s, p, end) {
                                if let Some(found) = self.run(s + 1, end + 1)? {
                                    return Ok(Some(found));
                                }
                            }
                            p = end + 1;
                        }
                        Some(b'+') => {
                            return if self.single(s, p, end) {
                                self.most(s + 1, p, end)
                            } else {
                                Ok(None)
                            }
                        }
                        Some(b'*') => return self.most(s, p, end),
                        Some(b'-') => loop {
                            if let Some(found) = self.run(s, end + 1)? {
                                return Ok(Some(found));
                            }
                            if !self.single(s, p, end) {
                                return Ok(None);
                            }
                            s += 1;
                        },
                        _ => {
                            if !self.single(s, p, end) {
                                return Ok(None);
                            }
                            (s, p) = (s + 1, end);
                        }
                    }
                }
            }
        }
    }

    fn most(&mut self, s: usize, p: usize, end: usize) -> Found<usize> {
        let mut n = 0;
        while self.single(s + n, p, end) {
            n += 1;
        }
        (self.steps)(n as u64)?;
        loop {
            if let Some(found) = self.run(s + n, end + 1)? {
                return Ok(Some(found));
            }
            if n == 0 {
                return Ok(None);
            }
            n -= 1;
        }
    }

    fn open(&mut self, s: usize, p: usize, length: Length) -> Found<usize> {
        if self.captures.len() >= CAPTURES {
            return Err("too many captures".into());
        }
        self.captures.push((s, length));
        let end = self.run(s, p)?;
        if end.is_none() {
            self.captures.pop();
        }
        Ok(end)
    }

    fn balance(&mut self, s: usize, open: u8, close: u8) -> Found<usize> {
        if self.text.get(s) != Some(&open) {
            return Ok(None);
        }
        let mut deep = 1;
        for at in s + 1..self.text.len() {
            (self.steps)(1)?;
            let c = self.text[at];
            if c == close {
                deep -= 1;
                if deep == 0 {
                    return Ok(Some(at + 1));
                }
            } else if c == open {
                deep += 1;
            }
        }
        Ok(None)
    }
}

/// One match: from, to, what was captured.
pub type Match = (usize, usize, Vec<Capture>);

/// The first match at or after `from`; at `from` alone with `here`. `steps` is asked for every step and may refuse.
pub fn search(
    text: &[u8],
    pattern: &[u8],
    from: usize,
    here: bool,
    steps: &mut dyn FnMut(u64) -> Result<(), String>,
) -> Result<Option<Match>, String> {
    let mut matcher = Matcher {
        text,
        pattern,
        captures: Vec::new(),
        depth: 0,
        steps,
    };
    for start in from..=text.len() {
        matcher.captures.clear();
        matcher.depth = 0;
        if let Some(end) = matcher.run(start, 0)? {
            let captures = (matcher.captures.iter()).map(|&(at, length)| match length {
                Length::Closed(len) => Capture::Text(at, at + len),
                Length::Place => Capture::Place(at + 1),
                Length::Open => Capture::Open,
            });
            return Ok(Some((start, end, captures.collect())));
        }
        if here {
            break;
        }
    }
    Ok(None)
}
