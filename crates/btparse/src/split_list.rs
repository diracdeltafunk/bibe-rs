//! `Text::BibTeX::split_list` as biber calls it (spec §5).

use crate::diag::{Diag, DiagKind};

/// Result of [`split_list`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitList<'a> {
    /// The pieces, borrowed from the input, never trimmed. `None` for an
    /// empty piece (Text::BibTeX returns `undef`), e.g. between `and and`.
    pub items: Vec<Option<&'a str>>,
    /// Warnings in Text::BibTeX's order, without file and line (callers add
    /// them with [`Diag::locate`]).
    pub diags: Vec<Diag>,
}

/// Split `s` on `delim` like Text::BibTeX (spec §5): a delimiter occurrence
/// counts only at brace depth 0, preceded and followed by exactly one ASCII
/// space that belongs to it, and compares ASCII-case-insensitively *on the
/// string side only* (the delimiter itself is not lower-cased). `desc` is
/// the item description of the warnings (`name` or `list item` in biber).
pub fn split_list<'a>(s: &'a str, delim: &str, desc: &'static str) -> SplitList<'a> {
    let b = s.as_bytes();
    let d = delim.as_bytes();
    let mut out = SplitList {
        items: Vec::new(),
        diags: Vec::new(),
    };
    if b.is_empty() {
        return out;
    }
    let mut depth = 0usize;
    let mut start = 0usize;
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i];
        if c == b'{' {
            depth += 1;
        } else if c == b'}' {
            if depth == 0 {
                out.diags
                    .push(Diag::new(DiagKind::Warning, 0, "unmatched '}' (ignoring)"));
            } else {
                depth -= 1;
            }
        } else if depth == 0
            && !d.is_empty()
            && i >= 1
            && b[i - 1] == b' '
            && i + d.len() < b.len()
            && b[i + d.len()] == b' '
            && b[i..i + d.len()]
                .iter()
                .zip(d)
                .all(|(x, y)| x.to_ascii_lowercase() == *y)
        {
            push_piece(&mut out, s, start, i - 1, desc);
            start = i + d.len() + 1;
            i += d.len();
            continue;
        }
        i += 1;
    }
    if depth > 0 {
        out.diags
            .push(Diag::new(DiagKind::Warning, 0, "unmatched '{' (ignoring)"));
    }
    push_piece(&mut out, s, start, b.len(), desc);
    out
}

fn push_piece<'a>(
    out: &mut SplitList<'a>,
    s: &'a str,
    start: usize,
    stop: usize,
    desc: &'static str,
) {
    let n = out.items.len() as u32 + 1;
    if stop <= start {
        let mut d = Diag::new(DiagKind::Warning, 0, format!("empty {desc}"));
        d.item = Some((desc, n));
        out.diags.push(d);
        out.items.push(None);
    } else {
        out.items.push(Some(&s[start..stop]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let items = |s, d| split_list(s, d, "name").items;
        assert_eq!(items("A and B", "and"), [Some("A"), Some("B")]);
        assert_eq!(items("A  and   B", "and"), [Some("A "), Some("  B")]);
        assert_eq!(items("A AND B", "and"), [Some("A"), Some("B")]);
        assert_eq!(items("A and B", "AND"), [Some("A and B")]);
        let r = split_list("A and and B", "and", "name");
        assert_eq!(r.items, [Some("A"), None, Some("B")]);
        assert_eq!(
            r.diags[0].clone().locate(3, None).render("f.bib"),
            "f.bib, line 3, name 2, warning: empty name"
        );
        assert_eq!(items(" and B", "and"), [None, Some("B")]);
        assert!(items("", "and").is_empty());
    }
}
