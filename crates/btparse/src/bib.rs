//! The `.bib` lexer and parser (spec §2–§3), reproducing Text::BibTeX 1.00's
//! token modes, error messages and recovery, and value post-processing.

use crate::diag::{Diag, DiagKind};
use crate::macros::MacroTable;

/// Classification of an entry by its type (spec §2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Metatype {
    /// Any type other than the three below.
    Regular,
    /// `@comment`
    Comment,
    /// `@preamble`
    Preamble,
    /// `@string`
    MacroDef,
}

/// One `name = value` of a regular or `@string` entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// Lower-cased (ASCII) field name.
    pub name: String,
    /// The post-processed value; `None` when Text::BibTeX yields `undef` (no
    /// value was parsed, or the value is a single macro without text).
    pub value: Option<String>,
    /// Line of the field name (`$entry->line($field)`).
    pub line: u32,
}

/// One entry as `Text::BibTeX::Entry->new($file)` returns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub metatype: Metatype,
    /// Lower-cased (ASCII) entry type.
    pub entry_type: String,
    /// The key of a regular entry, case preserved. `None` if absent/unparsed.
    pub key: Option<String>,
    /// Fields in source order, *including* duplicates (Text::BibTeX's
    /// `fieldlist`). See [`Entry::get`] for `get` semantics.
    pub fields: Vec<Field>,
    /// The value of `@preamble`/`@comment` entries (`None` = undef).
    pub value: Option<String>,
    /// `parse_ok`: false after any syntax or lexical *error*.
    pub parse_ok: bool,
    /// Line of the `@` (`$entry->line`).
    pub line: u32,
    /// Diagnostics reported while this entry was read (including warnings
    /// about junk *after* it, which Text::BibTeX reports when it reads ahead).
    pub diags: Vec<Diag>,
}

impl Entry {
    /// `$entry->get($field)`: the value of the *last* occurrence.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .rev()
            .find(|f| f.name == name)
            .and_then(|f| f.value.as_deref())
    }

    /// `$entry->exists($field)`.
    pub fn exists(&self, name: &str) -> bool {
        self.fields.iter().any(|f| f.name == name)
    }

    /// `$entry->line($field)`: the line of the *last* occurrence.
    pub fn field_line(&self, name: &str) -> Option<u32> {
        self.fields
            .iter()
            .rev()
            .find(|f| f.name == name)
            .map(|f| f.line)
    }

    /// `map { [$_, $entry->get($_)] } $entry->fieldlist`: every occurrence
    /// paired with the value of the last occurrence of that name.
    pub fn fieldlist_values(&self) -> impl Iterator<Item = (&str, Option<&str>)> {
        self.fields
            .iter()
            .map(|f| (f.name.as_str(), self.get(&f.name)))
    }
}

/// Text::BibTeX's process-global state: the macro table, which persists
/// across files.
#[derive(Clone, Debug)]
pub struct BtState {
    pub macros: MacroTable,
}

impl Default for BtState {
    /// The state right after Text::BibTeX is loaded (month macros defined).
    fn default() -> Self {
        Self::new(MacroTable::text_bibtex_initial())
    }
}

impl BtState {
    pub fn new(macros: MacroTable) -> Self {
        BtState { macros }
    }

    /// State as in biber before reading its first data source.
    pub fn biber() -> Self {
        Self::new(MacroTable::biber_initial())
    }

    /// Parse a whole file, collecting what biber's `while (Entry->new)` loop
    /// sees: the entries and the diagnostics.
    pub fn parse(&mut self, src: &str) -> ParsedFile {
        let mut p = Parser::new(src, self);
        let entries: Vec<Entry> = p.by_ref().collect();
        let trailing = std::mem::take(&mut p.pending);
        ParsedFile {
            entries,
            trailing_diags: trailing,
        }
    }
}

/// Result of [`BtState::parse`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedFile {
    pub entries: Vec<Entry>,
    /// Diagnostics reported after the last entry was returned.
    pub trailing_diags: Vec<Diag>,
}

impl ParsedFile {
    /// All diagnostics in report order.
    pub fn all_diags(&self) -> impl Iterator<Item = &Diag> {
        self.entries
            .iter()
            .flat_map(|e| e.diags.iter())
            .chain(self.trailing_diags.iter())
    }
}

// ---------------------------------------------------------------------------
// Lexer

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Top,
    AfterAt,
    AfterType,
    InEntry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Tk {
    At,
    Number,
    Name,
    EntryOpen,
    EntryClose,
    Equals,
    Hash,
    Comma,
    Str,
    /// the `"` returned after a comment entry with a bad delimiter
    Junk,
    Eof,
}

#[derive(Clone, Debug)]
struct Token {
    kind: Tk,
    /// For Name/Number: the text. For Str: the processed content *without*
    /// delimiters. Otherwise empty.
    text: Vec<u8>,
    /// For Str: opening delimiter (`{`, `"` or `(`).
    delim: u8,
    /// For EntryOpen/EntryClose: the character.
    ch: u8,
    /// Line at the end of the token (where diagnostics about it are reported).
    line: u32,
    /// Byte offset and line of the token's first character.
    start: usize,
    start_line: u32,
}

impl Token {
    /// A NAME or NUMBER starting with `@` inside an entry: Text::BibTeX takes
    /// it for the start of a new entry where it expects a field name, a
    /// comma, a `=` or the end of the entry (spec §3.3).
    fn is_at_name(&self) -> bool {
        matches!(self.kind, Tk::Name | Tk::Number) && self.text.first() == Some(&b'@')
    }

    /// The text Text::BibTeX shows in `found "<text>"`: at most 200 bytes
    /// (cut at a character boundary), followed by `...` if it is longer.
    fn found_text(&self) -> String {
        let mut t = self.full_text();
        if t.len() > FOUND_MAX {
            let mut cut = FOUND_MAX;
            while !t.is_char_boundary(cut) {
                cut -= 1;
            }
            t.truncate(cut);
            t.push_str("...");
        }
        t
    }

    fn full_text(&self) -> String {
        match self.kind {
            Tk::Name | Tk::Number => String::from_utf8_lossy(&self.text).into_owned(),
            Tk::Str => {
                let close = match self.delim {
                    b'{' => b'}',
                    b'(' => b')',
                    d => d,
                };
                let mut v = Vec::with_capacity(self.text.len() + 2);
                v.push(self.delim);
                v.extend_from_slice(&self.text);
                v.push(close);
                String::from_utf8_lossy(&v).into_owned()
            }
            Tk::At => "@".into(),
            Tk::Equals => "=".into(),
            Tk::Hash => "#".into(),
            Tk::Comma => ",".into(),
            Tk::Junk => "\"".into(),
            Tk::EntryOpen | Tk::EntryClose => (self.ch as char).to_string(),
            Tk::Eof => String::new(),
        }
    }
}

/// The longest token text shown in a syntax error, in bytes.
const FOUND_MAX: usize = 200;

fn describe(t: Tk) -> &'static str {
    match t {
        Tk::Number => "number",
        Tk::Name => "name (entry type, key, field, or macro name)",
        Tk::EntryOpen => "start of entry (\"{\" or \"(\")",
        Tk::EntryClose => "end of entry (\"}\" or \")\")",
        Tk::Str => "quoted string ({...} or \"...\")",
        Tk::Equals => "\"=\"",
        Tk::Comma => "\",\"",
        Tk::Hash => "\"#\"",
        Tk::At => "\"@\"",
        Tk::Junk | Tk::Eof => "end of input",
    }
}

#[inline]
fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

/// Bytes that may appear in a NAME token outside the top level (spec §2.2).
#[inline]
fn is_name_byte(b: u8) -> bool {
    !(b < 0x20
        || b == 0x7f
        || matches!(
            b,
            b' ' | b'"' | b'#' | b'%' | b'\'' | b'(' | b')' | b',' | b'=' | b'{' | b'}' | b'\\'
        ))
}

/// Bytes of string text that [`Lexer::read_string`] and
/// [`Lexer::piece_char`] copy unchanged without any other effect than ending
/// the start of a piece (everything but delimiters, braces, NUL and the bytes
/// with special piece handling).
#[inline]
fn is_plain_string_byte(b: u8) -> bool {
    !matches!(
        b,
        b'{' | b'}' | b'"' | b'(' | b')' | b'\\' | b'\n' | b'\r' | b'\t' | 0x0b | 0x0c | 0
    )
}

/// Characters that are invalid tokens outside the top level (reported and
/// skipped).
#[inline]
fn is_invalid_byte(b: u8) -> bool {
    (b < 0x20 && !is_ws(b)) || b == 0x7f || b == b'\'' || b == b'\\'
}

fn metatype_of(name: &[u8]) -> Metatype {
    match lower(&String::from_utf8_lossy(name)).as_str() {
        "comment" => Metatype::Comment,
        "preamble" => Metatype::Preamble,
        "string" => Metatype::MacroDef,
        _ => Metatype::Regular,
    }
}

/// Text::BibTeX's lower-casing of entry types, field and macro names: every
/// character's (context-free) lower case, as Perl's `lc` (spec §2.4).
pub(crate) fn lower(s: &str) -> String {
    if s.is_ascii() {
        s.to_ascii_lowercase()
    } else {
        s.chars().flat_map(char::to_lowercase).collect()
    }
}

/// The warning for a NUL byte (Text::BibTeX checks its input as UTF-8 and
/// replaces the byte with U+FFFD, spec §2.6).
const NUL_WARNING: &str = "invalid UTF-8 byte sequence (replaced with U+FFFD)";
const REPLACEMENT: &[u8] = "\u{FFFD}".as_bytes();

/// Piece state while reading string text (spec §2.6).
struct Pieces {
    /// inside a newline piece: whitespace becomes spaces
    in_w: bool,
    /// at the first character of a piece
    at_start: bool,
}

impl Pieces {
    fn new() -> Self {
        Pieces {
            in_w: false,
            at_start: true,
        }
    }

    fn boundary(&mut self) {
        self.in_w = false;
        self.at_start = true;
    }
}

struct Lexer<'s> {
    src: &'s [u8],
    pos: usize,
    line: u32,
    mode: Mode,
    metatype: Metatype,
    opener: u8,
    /// characters of junk seen at the top level since the last `@`
    junk: usize,
    /// the previous top-level character was junk (a `%` then does not start
    /// a comment)
    junk_run: bool,
    /// the line of the last NUL warning: Text::BibTeX 1.00 warns about NUL
    /// bytes at most once per line, wherever they are (Z-006..Z-009)
    nul_warned_line: Option<u32>,
}

impl<'s> Lexer<'s> {
    fn warn(&self, out: &mut Vec<Diag>, msg: impl Into<String>) {
        out.push(Diag::new(DiagKind::Warning, self.line, msg));
    }

    /// Warn about a NUL byte, unless this line already had that warning.
    fn warn_nul(&mut self, out: &mut Vec<Diag>) {
        if self.nul_warned_line != Some(self.line) {
            self.nul_warned_line = Some(self.line);
            self.warn(out, NUL_WARNING);
        }
    }

    /// Skip a `%` comment, up to and including the newline (or to the end of
    /// the input).
    fn skip_comment(&mut self) {
        match memchr::memchr(b'\n', &self.src[self.pos..]) {
            Some(off) => {
                self.pos += off + 1;
                self.line += 1;
            }
            None => self.pos = self.src.len(),
        }
    }

    /// Report and skip an invalid character (spec §2.2).
    fn invalid(&mut self, out: &mut Vec<Diag>) {
        let b = self.src[self.pos];
        let msg = if b == b'\'' || b == b'\\' {
            format!("invalid token (text was '{}')", b as char)
        } else {
            format!("invalid token (character \\x{b:02X})")
        };
        self.warn(out, msg);
        self.pos += 1;
    }

    fn string_token(&self, text: Vec<u8>, delim: u8, start: usize, start_line: u32) -> Token {
        Token {
            kind: Tk::Str,
            text,
            delim,
            ch: 0,
            line: self.line,
            start,
            start_line,
        }
    }

    fn simple(&self, kind: Tk, ch: u8, start: usize, start_line: u32) -> Token {
        Token {
            kind,
            text: Vec::new(),
            delim: 0,
            ch,
            line: self.line,
            start,
            start_line,
        }
    }

    /// Read a `{...}` (depth-balanced) or `"..."` string starting at `pos`
    /// (which holds the delimiter). Returns None at end of input.
    fn read_string(&mut self, out: &mut Vec<Diag>) -> Option<Token> {
        let start = self.pos;
        let start_line = self.line;
        let delim = self.src[self.pos];
        self.pos += 1;
        // (capacity: up to the first possible closing delimiter)
        let close = if delim == b'{' { b'}' } else { delim };
        let guess = memchr::memchr(close, &self.src[self.pos..]).unwrap_or(0);
        let mut text = Vec::with_capacity(guess);
        let mut depth: usize = if delim == b'{' { 1 } else { 0 };
        let mut ps = Pieces::new();
        let mut runaway_warned = false;
        while self.pos < self.src.len() {
            // Fast path: a run of bytes that `piece_char` just copies.
            let run = self.plain_run();
            if run > 0 {
                text.extend_from_slice(&self.src[self.pos..self.pos + run]);
                self.pos += run;
                ps.at_start = false;
                continue;
            }
            let b = self.src[self.pos];
            self.pos += 1;
            if b == b'\n' && !runaway_warned && self.looks_like_field(self.pos) {
                runaway_warned = true;
                out.push(Diag::new(
                    DiagKind::Warning,
                    self.line + 1,
                    format!("possible runaway string started at line {start_line}"),
                ));
            }
            match b {
                b'{' => {
                    depth += 1;
                    ps.boundary();
                    text.push(b);
                }
                b'}' => {
                    ps.boundary();
                    if depth == 0 {
                        out.push(Diag::new(
                            DiagKind::Error,
                            self.line,
                            "unbalanced braces: too many }'s",
                        ));
                        text.push(b);
                        continue;
                    }
                    depth -= 1;
                    if depth == 0 && delim == b'{' {
                        return Some(self.string_token(text, delim, start, start_line));
                    }
                    text.push(b);
                }
                b'"' if delim == b'"' && depth == 0 => {
                    return Some(self.string_token(text, delim, start, start_line));
                }
                0 => {
                    self.warn_nul(out);
                    text.extend_from_slice(REPLACEMENT);
                    ps.at_start = false;
                }
                _ => self.piece_char(b, &mut text, &mut ps),
            }
        }
        None
    }

    /// Does the line starting at `i` look like `name =` (spec §2.6)?
    fn looks_like_field(&self, mut i: usize) -> bool {
        let s = self.src;
        while i < s.len() && matches!(s[i], b' ' | b'\t') {
            i += 1;
        }
        if i >= s.len() || !s[i].is_ascii_alphabetic() {
            return false;
        }
        while i < s.len()
            && (s[i].is_ascii_alphanumeric()
                || matches!(s[i], b':' | b'+' | b'/' | b'\'' | b'.' | b'-'))
        {
            i += 1;
        }
        while i < s.len() && matches!(s[i], b' ' | b'\t') {
            i += 1;
        }
        i < s.len() && s[i] == b'='
    }

    /// The length of the run of [`is_plain_string_byte`]s at `pos`.
    #[inline]
    fn plain_run(&self) -> usize {
        let rest = &self.src[self.pos..];
        rest.iter()
            .position(|&b| !is_plain_string_byte(b))
            .unwrap_or(rest.len())
    }

    /// One character of string text other than a brace or the closing
    /// delimiter (spec §2.6: newline/tab conversion by "pieces").
    fn piece_char(&mut self, b: u8, text: &mut Vec<u8>, ps: &mut Pieces) {
        match b {
            b'\n' => {
                self.line += 1;
                text.push(b' ');
                ps.in_w = true;
                ps.at_start = false;
            }
            b'"' => {
                text.push(b);
                ps.boundary();
            }
            b'\r' => ps.at_start = false,
            b'(' | b')' => {
                text.push(b);
                ps.boundary();
            }
            b'\\' => {
                text.push(b);
                ps.in_w = false;
                ps.at_start = false;
            }
            b'\t' | 0x0b | 0x0c if ps.in_w => text.push(b' '),
            b'\t'
                if ps.at_start
                    && matches!(
                        self.src.get(self.pos),
                        None | Some(b'{' | b'}' | b'"' | b'\n' | b'(' | b')')
                    ) =>
            {
                text.push(b' ');
                ps.at_start = false;
            }
            _ => {
                text.push(b);
                ps.at_start = false;
            }
        }
    }

    /// Read the body of `@comment{...}` / `@comment(...)`.
    fn read_comment(&mut self, out: &mut Vec<Diag>) -> Option<Token> {
        let delim = self.src[self.pos];
        if delim == b'{' {
            return self.read_string(out);
        }
        let start = self.pos;
        let start_line = self.line;
        self.pos += 1;
        let mut text = Vec::new();
        let mut pdepth = 0usize;
        let mut bdepth = 0usize;
        let mut ps = Pieces::new();
        let mut runaway_warned = false;
        while self.pos < self.src.len() {
            let b = self.src[self.pos];
            self.pos += 1;
            if b == b'\n' && !runaway_warned && self.looks_like_field(self.pos) {
                runaway_warned = true;
                out.push(Diag::new(
                    DiagKind::Warning,
                    self.line + 1,
                    format!("possible runaway string started at line {start_line}"),
                ));
            }
            match b {
                b'(' => {
                    pdepth += 1;
                    text.push(b);
                }
                b')' => {
                    if pdepth == 0 {
                        if bdepth > 0 {
                            out.push(Diag::new(
                                DiagKind::Error,
                                self.line,
                                "unbalanced braces: too many {'s",
                            ));
                        }
                        return Some(self.string_token(text, delim, start, start_line));
                    }
                    pdepth -= 1;
                    text.push(b);
                }
                b'{' => {
                    bdepth += 1;
                    ps.boundary();
                    text.push(b);
                }
                b'}' => {
                    ps.boundary();
                    if bdepth == 0 {
                        out.push(Diag::new(
                            DiagKind::Error,
                            self.line,
                            "unbalanced braces: too many }'s",
                        ));
                    } else {
                        bdepth -= 1;
                    }
                    text.push(b);
                }
                0 => {
                    self.warn_nul(out);
                    text.extend_from_slice(REPLACEMENT);
                    ps.at_start = false;
                }
                _ => self.piece_char(b, &mut text, &mut ps),
            }
        }
        None
    }

    /// Move to `pos`/`line` in top-level mode.
    fn restart_at(&mut self, pos: usize, line: u32) {
        self.pos = pos;
        self.line = line;
        self.mode = Mode::Top;
        self.junk = 0;
        self.junk_run = false;
    }

    /// Skip to the next `@` without looking at anything in between (no
    /// junk, `%` does not start a comment): what Text::BibTeX does after
    /// `@comment` without a body (spec §2.5).
    fn skip_to_at(&mut self, from: usize, line: u32) {
        let rest = &self.src[from..];
        let off = memchr::memchr(b'@', rest).unwrap_or(rest.len());
        let lines = memchr::memchr_iter(b'\n', &rest[..off]).count() as u32;
        self.restart_at(from + off, line + lines);
    }

    fn next(&mut self, out: &mut Vec<Diag>) -> Token {
        loop {
            if self.pos >= self.src.len() {
                return self.simple(Tk::Eof, 0, self.pos, self.line);
            }
            let b = self.src[self.pos];
            if self.mode == Mode::Top {
                match b {
                    b'@' => {
                        self.junk_run = false;
                        if self.junk > 0 {
                            self.warn(
                                out,
                                format!("{} characters of junk seen at toplevel", self.junk),
                            );
                            self.junk = 0;
                        }
                        let start = self.pos;
                        self.pos += 1;
                        self.mode = Mode::AfterAt;
                        return self.simple(Tk::At, b'@', start, self.line);
                    }
                    // (a `%` with no newline after it is junk, spec §2.3)
                    b'%' if !self.junk_run
                        && memchr::memchr(b'\n', &self.src[self.pos..]).is_some() =>
                    {
                        self.skip_comment()
                    }
                    b'\n' => {
                        self.junk_run = false;
                        self.line += 1;
                        self.pos += 1;
                    }
                    _ if is_ws(b) => {
                        self.junk_run = false;
                        self.pos += 1;
                    }
                    _ => {
                        if b == 0 {
                            self.warn_nul(out);
                        }
                        self.junk_run = true;
                        // junk is counted in characters
                        if b & 0xC0 != 0x80 {
                            self.junk += 1;
                        }
                        self.pos += 1;
                    }
                }
                continue;
            }
            let start = self.pos;
            let start_line = self.line;
            match b {
                b'\n' => {
                    self.line += 1;
                    self.pos += 1;
                }
                _ if is_ws(b) => self.pos += 1,
                b'%' => self.skip_comment(),
                b'{' | b'(' => match self.mode {
                    Mode::AfterType => {
                        if self.metatype == Metatype::Comment {
                            match self.read_comment(out) {
                                Some(t) => {
                                    self.mode = Mode::Top;
                                    return t;
                                }
                                None => return self.simple(Tk::Eof, 0, self.pos, self.line),
                            }
                        }
                        self.pos += 1;
                        self.opener = b;
                        self.mode = Mode::InEntry;
                        return self.simple(Tk::EntryOpen, b, start, start_line);
                    }
                    Mode::InEntry if b == b'{' => {
                        return match self.read_string(out) {
                            Some(t) => t,
                            None => self.simple(Tk::Eof, 0, self.pos, self.line),
                        };
                    }
                    _ => {
                        self.warn(
                            out,
                            format!(
                                "\"{}\" in strange place -- should get a syntax error",
                                b as char
                            ),
                        );
                        self.pos += 1;
                        return self.simple(Tk::EntryOpen, b, start, start_line);
                    }
                },
                b'}' | b')' => {
                    self.pos += 1;
                    if self.mode == Mode::InEntry {
                        let want = if self.opener == b'(' { b')' } else { b'}' };
                        if b != want {
                            self.warn(
                                out,
                                format!(
                                    "entry started with \"{}\", but ends with \"{}\"",
                                    self.opener as char, b as char
                                ),
                            );
                        }
                        self.mode = Mode::Top;
                    } else {
                        self.warn(
                            out,
                            format!(
                                "\"{}\" in strange place -- should get a syntax error",
                                b as char
                            ),
                        );
                    }
                    return self.simple(Tk::EntryClose, b, start, start_line);
                }
                b'"' => {
                    if self.mode != Mode::InEntry {
                        if self.mode == Mode::AfterType && self.metatype == Metatype::Comment {
                            out.push(Diag::new(
                                DiagKind::Error,
                                self.line,
                                "comment entries must be delimited by either braces or parentheses",
                            ));
                            self.pos += 1;
                            self.mode = Mode::Top;
                            return self.simple(Tk::Junk, b'"', start, start_line);
                        }
                        self.warn(out, "start of string seen at weird place");
                    }
                    return match self.read_string(out) {
                        Some(t) => t,
                        None => self.simple(Tk::Eof, 0, self.pos, self.line),
                    };
                }
                b'#' => {
                    self.pos += 1;
                    return self.simple(Tk::Hash, b, start, start_line);
                }
                b'=' => {
                    self.pos += 1;
                    return self.simple(Tk::Equals, b, start, start_line);
                }
                b',' => {
                    self.pos += 1;
                    return self.simple(Tk::Comma, b, start, start_line);
                }
                _ if is_invalid_byte(b) => self.invalid(out),
                _ => {
                    while self.pos < self.src.len() && is_name_byte(self.src[self.pos]) {
                        self.pos += 1;
                    }
                    let text = self.src[start..self.pos].to_vec();
                    let kind = if text.iter().all(u8::is_ascii_digit) {
                        Tk::Number
                    } else {
                        Tk::Name
                    };
                    if self.mode == Mode::AfterAt && kind == Tk::Name {
                        self.mode = Mode::AfterType;
                        self.metatype = metatype_of(&text);
                    }
                    return Token {
                        kind,
                        text,
                        delim: 0,
                        ch: 0,
                        line: self.line,
                        start,
                        start_line,
                    };
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Parser

/// A piece of a value before post-processing.
enum Piece {
    Str(Vec<u8>),
    Num(Vec<u8>),
    Macro(Vec<u8>, u32),
}

struct RawField {
    name: Vec<u8>,
    line: u32,
    pieces: Option<Vec<Piece>>,
}

/// Streaming parser over one file. Yields one [`Entry`] per
/// `Text::BibTeX::Entry->new` call that returns an entry.
pub struct Parser<'s, 'st> {
    lx: Lexer<'s>,
    st: &'st mut BtState,
    la: Option<Token>,
    pending: Vec<Diag>,
    ok: bool,
    /// The entry was abandoned at a `@` name (spec §3.3); parsing goes on
    /// from that `@`.
    aborted: bool,
    started: bool,
    done: bool,
}

/// Token sets for resynchronisation (bit per [`Tk`]).
type Set = u32;
const fn bit(t: Tk) -> Set {
    1 << (t as u32)
}
const FOLLOW_ENTRY: Set = bit(Tk::At);
const FOLLOW_CONTENTS: Set = bit(Tk::EntryClose);
const FOLLOW_FIELD: Set = bit(Tk::Comma) | bit(Tk::EntryClose);
const FOLLOW_SIMPLE: Set = bit(Tk::Hash) | bit(Tk::Comma) | bit(Tk::EntryClose);

impl<'s, 'st> Parser<'s, 'st> {
    pub fn new(src: &'s str, st: &'st mut BtState) -> Self {
        Parser {
            lx: Lexer {
                src: src.as_bytes(),
                pos: 0,
                line: 1,
                mode: Mode::Top,
                metatype: Metatype::Regular,
                opener: b'{',
                junk: 0,
                junk_run: false,
                nul_warned_line: None,
            },
            st,
            la: None,
            pending: Vec::new(),
            ok: true,
            aborted: false,
            started: false,
            done: false,
        }
    }

    fn la(&self) -> &Token {
        self.la.as_ref().expect("lookahead")
    }

    /// Read the lookahead if it is pending.
    fn fill(&mut self) {
        if self.la.is_none() {
            let t = self.lx.next(&mut self.pending);
            self.la = Some(t);
        }
    }

    fn lk(&self) -> Tk {
        self.la().kind
    }

    fn consume(&mut self) -> Token {
        let next = self.lx.next(&mut self.pending);
        if self.pending.iter().any(|d| d.kind == DiagKind::Error) {
            self.ok = false;
        }
        std::mem::replace(self.la.as_mut().expect("lookahead"), next)
    }

    fn syntax(&mut self, msg: String) {
        let line = self.la().line;
        self.pending
            .push(Diag::new(DiagKind::SyntaxError, line, msg));
        self.ok = false;
    }

    /// `syntax error: found "X", expected ...` for lookahead not in `expected`.
    fn error_expected(&mut self, expected: &[Tk], suffix: &str) {
        let mut exp: Vec<Tk> = expected.to_vec();
        exp.sort();
        let list = match exp.len() {
            1 => describe(exp[0]).to_string(),
            n => {
                let head: Vec<&str> = exp[..n - 1].iter().map(|&t| describe(t)).collect();
                format!("one of: {} or {}", head.join(", "), describe(exp[n - 1]))
            }
        };
        let msg = if self.lk() == Tk::Eof {
            format!("at end of input, expected {list}{suffix}")
        } else {
            format!(
                "found \"{}\", expected {list}{suffix}",
                self.la().found_text()
            )
        };
        self.syntax(msg);
    }

    /// Give up the current entry and go on at the `@` the lookahead starts
    /// with (spec §3.3).
    fn restart_at_lookahead(&mut self) {
        let (start, line) = (self.la().start, self.la().start_line);
        self.lx.restart_at(start, line);
        self.la = None;
    }

    /// Skip tokens up to one in `set` or the end of input (spec §3.4). A `@`
    /// name on the way abandons the entry.
    fn resync(&mut self, set: Set) {
        loop {
            let t = self.lk();
            if set & bit(t) != 0 || t == Tk::Eof {
                return;
            }
            if self.la().is_at_name() {
                self.aborted = true;
                self.restart_at_lookahead();
                return;
            }
            self.consume();
        }
    }

    /// After `expected end of entry ... (skipping to next "@")`: drop the
    /// lookahead (unless it is a `@` name) and scan at the top level.
    fn skip_to_next_at(&mut self) {
        if self.lk() == Tk::Eof {
            return;
        }
        if self.la().is_at_name() {
            self.restart_at_lookahead();
            return;
        }
        let (pos, line) = (self.lx.pos, self.lx.line);
        self.lx.restart_at(pos, line);
        // (the scan to the next `@` happens before post-processing)
        self.la = None;
        self.fill();
    }

    fn simple_value(&mut self, pieces: &mut Vec<Piece>) {
        match self.lk() {
            Tk::Str => {
                let t = self.consume();
                pieces.push(Piece::Str(t.text));
            }
            Tk::Number => {
                let t = self.consume();
                pieces.push(Piece::Num(t.text));
            }
            Tk::Name => {
                let t = self.consume();
                pieces.push(Piece::Macro(t.text, t.line));
            }
            _ => {
                self.error_expected(&[Tk::Number, Tk::Name, Tk::Str], "");
                self.resync(FOLLOW_SIMPLE);
            }
        }
    }

    fn value(&mut self) -> Vec<Piece> {
        let mut pieces = Vec::new();
        self.simple_value(&mut pieces);
        while !self.aborted && self.lk() == Tk::Hash {
            self.consume();
            self.simple_value(&mut pieces);
        }
        pieces
    }

    fn field(&mut self, fields: &mut Vec<RawField>) {
        // the name is checked before the next token is read (spec section 3.2)
        if self.la().text.first().is_some_and(u8::is_ascii_digit) {
            let msg = format!(
                "invalid field name \"{}\": cannot start with digit",
                String::from_utf8_lossy(&self.la().text)
            );
            let line = self.la().line;
            self.pending
                .push(Diag::new(DiagKind::SyntaxError, line, msg));
            self.ok = false;
        }
        let t = self.consume(); // NAME
        let idx = fields.len();
        fields.push(RawField {
            name: t.text,
            line: t.line,
            pieces: None,
        });
        if self.lk() != Tk::Equals {
            self.error_expected(&[Tk::Equals], "");
            self.resync(FOLLOW_FIELD);
            return;
        }
        self.consume();
        let pieces = self.value();
        fields[idx].pieces = Some(pieces);
    }

    fn fields(&mut self, fields: &mut Vec<RawField>) {
        loop {
            match self.lk() {
                Tk::Name if !self.la().is_at_name() => {
                    self.field(fields);
                    if !self.aborted && self.lk() == Tk::Comma {
                        self.consume();
                        continue;
                    }
                    return;
                }
                // (a `@` name: the end of the entry is reported)
                Tk::EntryClose | Tk::Name => return,
                _ if self.la().is_at_name() => return,
                _ => {
                    self.error_expected(&[Tk::Name, Tk::EntryClose], "");
                    self.resync(FOLLOW_CONTENTS);
                    return;
                }
            }
        }
    }

    /// Post-process pieces into a value (spec §4.1). `collapse`: field and
    /// preamble values; macro definitions are not collapsed.
    fn expand(
        &mut self,
        pieces: &[Piece],
        collapse: bool,
        diags: &mut Vec<Diag>,
    ) -> Option<String> {
        let mut out: Vec<u8> = Vec::new();
        let mut defined_any = false;
        for p in pieces {
            match p {
                Piece::Str(t) | Piece::Num(t) => {
                    out.extend_from_slice(t);
                    defined_any = true;
                }
                Piece::Macro(name, line) => {
                    let name = String::from_utf8_lossy(name);
                    match self.st.macros.lookup(&name) {
                        Some(Some(v)) => {
                            out.extend_from_slice(v.as_bytes());
                            defined_any = true;
                        }
                        Some(None) => {}
                        None => diags.push(Diag::new(
                            DiagKind::Warning,
                            *line,
                            format!("undefined macro \"{name}\""),
                        )),
                    }
                }
            }
        }
        if pieces.is_empty() || (pieces.len() == 1 && !defined_any) {
            return None;
        }
        if collapse {
            collapse_spaces_in_place(&mut out);
        }
        Some(bytes_to_string(out))
    }

    /// [`expand`](Self::expand) consuming the pieces: a single string or
    /// number piece becomes the value without a copy.
    fn expand_owned(
        &mut self,
        mut pieces: Vec<Piece>,
        collapse: bool,
        diags: &mut Vec<Diag>,
    ) -> Option<String> {
        if let [Piece::Str(_) | Piece::Num(_)] = pieces.as_slice()
            && let Some(Piece::Str(mut out) | Piece::Num(mut out)) = pieces.pop()
        {
            if collapse {
                collapse_spaces_in_place(&mut out);
            }
            return Some(bytes_to_string(out));
        }
        self.expand(&pieces, collapse, diags)
    }

    /// One call of `Text::BibTeX::Entry->new`, up to the entry it returns
    /// (`None`: the input is exhausted).
    fn parse_entry(&mut self) -> Option<Entry> {
        loop {
            self.fill();
            if self.lk() == Tk::Eof {
                return None;
            }
            if let Some(e) = self.try_entry() {
                return Some(e);
            }
        }
    }

    /// Parse from the lookahead `@`. `None` if no entry results (a missing
    /// entry type, a `@comment` without a body); parsing then goes on.
    fn try_entry(&mut self) -> Option<Entry> {
        self.ok = true;
        self.aborted = false;
        let mut diags = std::mem::take(&mut self.pending);
        if self.lk() != Tk::At {
            // only reachable after an unusual recovery
            self.error_expected(&[Tk::At], "");
            self.resync(FOLLOW_ENTRY);
            diags.append(&mut self.pending);
            self.pending = diags;
            return None;
        }
        let at_line = self.la().line;
        self.consume();
        if self.lk() != Tk::Name {
            self.error_expected(&[Tk::Name], "");
            self.resync(FOLLOW_ENTRY);
            diags.append(&mut self.pending);
            self.pending = diags;
            return None;
        }
        let ty = self.consume();
        let metatype = metatype_of(&ty.text);
        let entry_type = lower(&String::from_utf8_lossy(&ty.text));
        let mut key: Option<String> = None;
        let mut fields: Vec<RawField> = Vec::new();
        let mut value_pieces: Option<Vec<Piece>> = None;
        let mut comment: Option<Vec<u8>> = None;

        if metatype == Metatype::Comment {
            match self.lk() {
                Tk::Str => comment = self.la.take().map(|t| t.text),
                Tk::Junk | Tk::Eof => {
                    self.error_expected(&[Tk::EntryOpen, Tk::Str], "");
                    self.resync(FOLLOW_ENTRY);
                }
                _ => {
                    // `@comment` without a body: everything up to the next
                    // `@` is ignored, silently (spec §2.5)
                    let (start, line) = (self.la().start, self.la().start_line);
                    self.lx.skip_to_at(start, line);
                    self.la = None;
                    diags.append(&mut self.pending);
                    self.pending = diags;
                    return None;
                }
            }
        } else {
            match self.lk() {
                Tk::EntryOpen => {
                    self.consume();
                    self.contents(metatype, &mut key, &mut fields, &mut value_pieces);
                    if !self.aborted {
                        if self.lk() == Tk::EntryClose {
                            // The entry is post-processed before the next
                            // token is read (its diagnostics come first).
                            self.la = None;
                        } else {
                            self.error_expected(&[Tk::EntryClose], " (skipping to next \"@\")");
                            self.skip_to_next_at();
                        }
                    }
                }
                _ if self.la().is_at_name() => {
                    self.error_expected(&[Tk::EntryClose], " (skipping to next \"@\")");
                    self.restart_at_lookahead();
                }
                Tk::Str => {
                    self.error_expected(&[Tk::EntryOpen], "");
                    self.resync(FOLLOW_ENTRY);
                }
                _ => {
                    self.error_expected(&[Tk::EntryOpen, Tk::Str], "");
                    self.resync(FOLLOW_ENTRY);
                }
            }
        }

        // post-processing
        diags.append(&mut self.pending);
        let parse_ok = self.ok;
        let mut out_fields = Vec::with_capacity(fields.len());
        for f in fields {
            let name = lower(&String::from_utf8_lossy(&f.name));
            if metatype != Metatype::MacroDef {
                let value = f
                    .pieces
                    .and_then(|p| self.expand_owned(p, true, &mut diags));
                out_fields.push(Field {
                    name,
                    value,
                    line: f.line,
                });
                continue;
            }
            // Each definition is made in turn, with the value expanded with
            // the definitions before it (spec §4.4).
            let value = match &f.pieces {
                Some(p) => self.expand(p, false, &mut diags),
                None => None,
            };
            // a definition whose value failed to parse defines nothing
            if f.pieces.as_ref().is_some_and(|p| !p.is_empty())
                && self.st.macros.define_opt(&name, value.as_deref())
            {
                diags.push(Diag::new(
                    DiagKind::Warning,
                    f.line,
                    format!("overriding existing definition of macro \"{name}\""),
                ));
            }
            out_fields.push(Field {
                name,
                value,
                line: f.line,
            });
        }
        let value = match metatype {
            Metatype::Preamble => match &value_pieces {
                Some(p) => self.expand(p, true, &mut diags),
                None => None,
            },
            Metatype::Comment => {
                comment.map(|c| String::from_utf8_lossy(&collapse_spaces(&c)).into_owned())
            }
            _ => None,
        };
        Some(Entry {
            metatype,
            entry_type,
            key,
            fields: out_fields,
            value,
            parse_ok,
            line: at_line,
            diags,
        })
    }

    /// The contents of an entry after its opening delimiter (spec §3).
    fn contents(
        &mut self,
        metatype: Metatype,
        key: &mut Option<String>,
        fields: &mut Vec<RawField>,
        value_pieces: &mut Option<Vec<Piece>>,
    ) {
        let la = self.lk();
        match metatype {
            Metatype::Regular if matches!(la, Tk::Name | Tk::Number) => {
                let t = self.consume();
                *key = Some(bytes_to_string(t.text));
                match self.lk() {
                    Tk::Comma => {
                        self.consume();
                        self.fields(fields);
                    }
                    // an entry without fields (spec §3)
                    Tk::EntryClose => {}
                    _ => {
                        self.error_expected(&[Tk::Comma], "");
                        self.resync(FOLLOW_CONTENTS);
                    }
                }
            }
            Metatype::MacroDef if matches!(la, Tk::Name | Tk::EntryClose) => self.fields(fields),
            Metatype::Preamble if matches!(la, Tk::Name | Tk::Number | Tk::Str) => {
                *value_pieces = Some(self.value());
            }
            _ => {
                self.error_expected(&[Tk::Number, Tk::Name, Tk::EntryClose, Tk::Str], "");
                self.resync(FOLLOW_CONTENTS);
            }
        }
    }
}

impl Parser<'_, '_> {
    /// Diagnostics reported after the last entry was returned (e.g. junk at
    /// the end of the file is never reported, but an error after the last
    /// entry is).
    pub fn take_pending(&mut self) -> Vec<Diag> {
        std::mem::take(&mut self.pending)
    }
}

impl Iterator for Parser<'_, '_> {
    type Item = Entry;

    fn next(&mut self) -> Option<Entry> {
        if self.done {
            return None;
        }
        if !self.started {
            self.started = true;
            self.fill();
            if self.lk() == Tk::Eof {
                // no entry at all: Text::BibTeX reports the missing "@"
                self.error_expected(&[Tk::At], "");
            }
        }
        let e = self.parse_entry();
        if e.is_none() {
            self.done = true;
        }
        e
    }
}

/// `String::from_utf8_lossy(&v).into_owned()`, without a copy when `v` is
/// valid UTF-8.
fn bytes_to_string(v: Vec<u8>) -> String {
    String::from_utf8(v).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

/// [`collapse_spaces`] in place.
fn collapse_spaces_in_place(s: &mut Vec<u8>) {
    let mut w = 0;
    let mut pending_space = false;
    for r in 0..s.len() {
        let b = s[r];
        if b == b' ' {
            pending_space = w > 0;
        } else {
            if pending_space {
                s[w] = b' ';
                w += 1;
                pending_space = false;
            }
            s[w] = b;
            w += 1;
        }
    }
    s.truncate(w);
}

/// btparse's whitespace collapsing: runs of ASCII spaces become one space,
/// leading and trailing spaces are removed. Other whitespace is untouched.
pub fn collapse_spaces(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    let mut pending_space = false;
    for &b in s {
        if b == b' ' {
            pending_space = !out.is_empty();
        } else {
            if pending_space {
                out.push(b' ');
                pending_space = false;
            }
            out.push(b);
        }
    }
    out
}
