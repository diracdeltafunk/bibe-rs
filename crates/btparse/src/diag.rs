//! Diagnostics in Text::BibTeX 1.00's exact textual form (spec §8).

use std::fmt;

/// How btparse classifies a message. The rendered class name depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiagKind {
    /// `... warning: <msg>`
    Warning,
    /// `... error: <msg>`
    Error,
    /// `... syntax error: <msg>`
    SyntaxError,
}

/// One diagnostic as a `Text::BibTeX::Error` object: its class, where it was
/// found and its message. [`Diag::render`] gives its `as_string`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Diag {
    pub kind: DiagKind,
    /// 1-based line number; 0 if unknown (not shown).
    pub line: u32,
    /// For problems with one item of a list or a name (`split_list`,
    /// `Text::BibTeX::Name`): the item's description and 1-based number,
    /// shown as `name 2, ...`.
    pub item: Option<(&'static str, u32)>,
    pub message: String,
}

impl Diag {
    pub(crate) fn new(kind: DiagKind, line: u32, message: impl Into<String>) -> Self {
        Diag {
            kind,
            line,
            item: None,
            message: message.into(),
        }
    }

    /// Set the line and the item a name/list diagnostic is about (biber
    /// passes the field's line and the name's number).
    pub fn locate(mut self, line: u32, item: Option<(&'static str, u32)>) -> Self {
        self.line = line;
        if item.is_some() {
            self.item = item;
        }
        self
    }

    /// `true` for the severity biber reports as an error (`severity eq 'error'`).
    pub fn is_error(&self) -> bool {
        matches!(self.kind, DiagKind::Error | DiagKind::SyntaxError)
    }

    /// `true` for the severity biber reports as a warning.
    pub fn is_warning(&self) -> bool {
        self.kind == DiagKind::Warning
    }

    /// `as_string`: `FILE, line N, DESC N, CLASS: MSG`, leaving out the
    /// parts that are unknown (an empty `file`, line 0, no item).
    pub fn render(&self, file: &str) -> String {
        let class = match self.kind {
            DiagKind::Warning => "warning",
            DiagKind::Error => "error",
            DiagKind::SyntaxError => "syntax error",
        };
        let mut s = String::with_capacity(file.len() + self.message.len() + 32);
        if !file.is_empty() {
            s.push_str(file);
            s.push_str(", ");
        }
        if self.line > 0 {
            s.push_str(&format!("line {}, ", self.line));
        }
        if let Some((desc, n)) = self.item {
            s.push_str(&format!("{desc} {n}, "));
        }
        s.push_str(class);
        s.push_str(": ");
        s.push_str(&self.message);
        s
    }
}

impl fmt::Display for Diag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render("<input>"))
    }
}
