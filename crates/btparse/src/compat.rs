//! biber's two-pass round trip (spec §9).
//!
//! biber parses each `.bib` twice: pass 1 (`parse_decode`) parses the file,
//! LaTeX-decodes every non-verbatim field value and writes a new BibTeX text,
//! which pass 2 (`cache_data`) parses again. The artefacts of that round trip
//! (decoded values with unbalanced braces changing the second parse, ...)
//! are visible in biber's output, so the pipeline reproduces them by running
//! the same text through [`crate::BtState::parse`] twice. This module builds
//! the pass-1 text. biber 2.23 lays it out so that every entry and field
//! starts on the same line as in the original file, so that the second parse
//! reports the original line numbers.

use std::borrow::Cow;

use crate::bib::{Entry, Metatype};

/// biber 2.23's pass-1 writer (`Biber::Input::file::bibtex::parse_decode`):
/// the decoded buffer and the line it is at.
#[derive(Debug)]
pub struct Reserialiser {
    out: String,
    line: u32,
}

impl Default for Reserialiser {
    fn default() -> Self {
        Self::new()
    }
}

impl Reserialiser {
    pub fn new() -> Self {
        Reserialiser {
            out: String::new(),
            line: 1,
        }
    }

    /// `$at_line`: move to line `l` (with newlines), or, if already there
    /// or past it, separate from what came before with a space.
    fn at_line(&mut self, l: u32) {
        if l > self.line {
            for _ in self.line..l {
                self.out.push('\n');
            }
            self.line = l;
        } else if !self.out.is_empty() && !self.out.ends_with('\n') {
            self.out.push(' ');
        }
    }

    /// `$put`.
    fn put(&mut self, s: &str) {
        self.out.push_str(s);
        self.line += memchr::memchr_iter(b'\n', s.as_bytes()).count() as u32;
    }

    /// Append `entry`. `value(i)` is the text written for field occurrence
    /// `i` of a regular entry (biber: the LaTeX-decoded `get`, unless the
    /// field is verbatim; `undef` is written as empty).
    pub fn entry<'e>(&mut self, entry: &'e Entry, mut value: impl FnMut(usize) -> Cow<'e, str>) {
        self.at_line(entry.line);
        match entry.metatype {
            Metatype::Regular => {
                self.put(&format!(
                    "@{}{{{},",
                    entry.entry_type,
                    entry.key.as_deref().unwrap_or("")
                ));
                for (i, f) in entry.fields.iter().enumerate() {
                    let v = value(i);
                    self.at_line(entry.field_line(&f.name).unwrap_or(f.line));
                    self.put(&format!("  {} = {{{v}}},", f.name));
                }
                self.put("}");
            }
            Metatype::Preamble => {
                self.put(&format!(
                    "@PREAMBLE{{\"{}\"}}",
                    entry.value.as_deref().unwrap_or("")
                ));
            }
            Metatype::Comment => {
                self.put(&format!(
                    "@COMMENT{{{}}}",
                    entry.value.as_deref().unwrap_or("")
                ));
            }
            Metatype::MacroDef => {
                self.put("@STRING{");
                for (i, (name, v)) in entry.fieldlist_values().enumerate() {
                    let sep = if i > 0 {
                        let line = entry.field_line(name).unwrap_or(0);
                        self.at_line(line);
                        ","
                    } else {
                        ""
                    };
                    self.put(&format!("{sep}{name} = {{{}}}", v.unwrap_or("")));
                }
                self.put("}");
            }
        }
    }

    /// The text written so far, taken (for writing it in pieces).
    pub fn take(&mut self) -> String {
        std::mem::take(&mut self.out)
    }

    /// The final text (`$put->("\n")`).
    pub fn finish(mut self) -> String {
        self.put("\n");
        self.out
    }
}

/// Pass-1 text for a whole file.
pub fn reserialise<'e>(
    entries: &'e [Entry],
    mut decode: impl FnMut(&'e str, &'e str) -> Cow<'e, str>,
) -> String {
    let mut r = Reserialiser::new();
    for e in entries {
        r.entry(e, |i| {
            let f = &e.fields[i];
            decode(&f.name, e.get(&f.name).unwrap_or(""))
        });
    }
    r.finish()
}

/// Does `{value}` lex back as exactly one braced string whose content is
/// `value`? False if the braces in `value` are unbalanced (e.g. a decoded
/// `\char"7B`), in which case pass 2 parses something else.
pub fn braces_round_trip(value: &str) -> bool {
    let mut depth = 0i64;
    for b in value.bytes() {
        match b {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BtState;

    #[test]
    fn keeps_lines() {
        let src = "\n@misc{k,\n  title = {x},\n\n  note = {y}} @misc{k2, a = {b}}\n@string{m = {x},\n n = {y}}\n";
        let p = BtState::biber().parse(src);
        let out = reserialise(&p.entries, |_, v| Cow::Borrowed(v));
        assert_eq!(
            out,
            "\n@misc{k,\n  title = {x},\n\n  note = {y},} @misc{k2,   a = {b},}\n@STRING{m = {x}\n,n = {y}}\n"
        );
        let q = BtState::biber().parse(&out);
        let lines: Vec<u32> = q.entries.iter().map(|e| e.line).collect();
        assert_eq!(lines, [2, 5, 6]);
        assert_eq!(q.entries[0].field_line("note"), Some(5));
    }
}
