//! Reproduced biber bugs (docs/compat.md §2). Each quirk is on by default
//! (biber's behaviour) and can be switched off with `--fix-quirks`.
//!
//! Quirks whose bug biber has since fixed are retired: they are listed in
//! [`RETIRED`] and `--fix-quirks` ignores them with a warning.

/// `--fix-quirks` names of quirks retired in bibers 0.2.23 because biber 2.23
/// fixed the bug (docs/compat.md §2).
pub const RETIRED: &[&str] = &[
    "blx-defaults-override-conf",
    "conf-labelalphanametemplate-last",
    "conf-sourcemaps-dropped",
    "uniquename-base-check-global",
    "duplicate-datalists",
    "smap-entrytarget-source",
    "smap-starnocited",
    "smap-mapuniq-outside-foreach",
    "sortkey-eval",
    "filter-readds-sets",
    "per-name-option-leak",
    "zero-is-empty",
    "bbl-comma-cleanup",
    "rangelen-zero-digit",
    "datefield-helper-mutation",
    "workuniq-skipbib-token",
    "uniquename-false-skips-entry",
    "uniquename-minyear-visibility",
    "uniquelist-minyear-double-count",
    "label-global-index-zero",
    "crossref-date-meta",
    "xdata-name-index",
    "xdata-rerefs",
    "dieondatamodel-no-exit",
    "clone-endyeardivision",
    "perlio-encoding-split",
    "bibtex-winters-typo",
    "bibtex-encoding-question-mark",
    "bibtex-unspecified-dates",
    "bibtex-literal-annotations",
    "tool-comments-last-file",
    "tool-drops-preambles",
    "unicode-output-nul-check",
];

/// A reproduced biber bug.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Quirk {
    /// BB-021 (`entry-scoped-options-ignored`): `getblxoption(undef, …)`
    /// cannot see per-entry options.
    EntryScopedOptionsIgnored,
    /// BB-042 (`sort-column-type`): a sort column's type comes from its first
    /// item only, and `labelyear`/`labelmonth`/`labelday` columns are strings.
    SortColumnType,
    /// BB-094 (`labelcache-field-key`): the labelalpha `v`/`l` width caches
    /// are keyed by field name only, per section, so a second data list or
    /// label part on the same field (other nameparts, name template or
    /// visibility) reuses the first one's cache.
    LabelcacheFieldKey,
    /// BB-026 (`shared-namelists`): inherited/XDATA name lists are shared
    /// with the parent (one name-list id), so per-list state is shared.
    SharedNamelists,
    /// BB-050 (`bltxml-eprint-attrs`): a misplaced parenthesis makes the
    /// biblatexml `eprint` `type`/`class` attributes ignored.
    BltxmlEprintAttrs,
    /// BB-051 (`bltxml-uri-escape`): biblatexml URIs are percent-escaped at
    /// input from NFD text (`urlraw` escaped too, `é` as `e%CC%81`).
    BltxmlUriEscape,
    /// BB-171 (`bltxml-relatedoptions`): `relatedoptions` is read
    /// from a `relatedoptions` attribute instead of `options`, so it is
    /// always empty.
    BltxmlRelatedoptions,
    /// BB-170 (`bltxml-namepart-initial`): the `initial` attribute
    /// of a simple `namepart` is read from the `name` element instead.
    BltxmlNamepartInitial,
    /// BB-172 (`bltxml-smap-matchi`): biblatexml source maps ignore
    /// `map_matchi`/`map_notmatchi` case-insensitivity for matches without
    /// replacement, and `map_notmatchi` is not negated.
    BltxmlSmapMatchi,
    /// BB-173 (`bltxml-smap-node-string`): mapping a field to a new
    /// (non-name) field, or using an XPath value as a string, stores the
    /// serialised XML of the source node instead of its text.
    BltxmlSmapNodeString,
    /// BB-182 (`bltxml-xsv-fields`): biblatexml output asks for fields of
    /// *datatype* `xsv` (it is a format), so xsv fields (`keywords`,
    /// `entryset`, `related`, …) are never written.
    BltxmlXsvFields,
    /// BB-183 (`bltxml-ids-output`): biblatexml output writes aliases as
    /// `<ids><list><item>`, but the reader expects `<ids><key>`, so they are
    /// lost on a round trip.
    BltxmlIdsOutput,
    /// BB-187 (`bltxml-name-annotations`): biblatexml output looks up name
    /// and name-part annotations with the name's index as the annotation
    /// name, so they are never written.
    BltxmlNameAnnotations,
    /// BB-174 (`bltxml-cited-aliases`): in cited-key (non-allkeys) mode
    /// biblatexml aliases (`<bltx:ids><bltx:key>`) are never consulted
    /// (biber looks for a `<bltx:id>` element), so citing an alias finds no
    /// entry.
    BltxmlCitedAliases,
    /// BB-175 (`bltxml-smap-new-entry-ns`): biblatexml `map_entry_new`
    /// creates an element named `bltx:entry` without a namespace, so XPaths
    /// on it fail ("Undefined namespace prefix" on stderr), `exists` is true
    /// and map steps never set its fields.
    BltxmlSmapNewEntryNs,
    /// (`libxml2-interleave`; a libxml2 2.9 bug, see biber-bugs.md "Not bugs"): biber
    /// validates with libxml2, whose interleave implementation rejects some
    /// valid documents when an interleave operand is itself an interleave
    /// (the generated biblatexml schema; `--validate-bltxml`).
    Libxml2Interleave,
    /// BB-168 (`utf16-chunk-surrogate`): a UTF-16 data
    /// source is read through PerlIO in 1024-byte chunks, and Encode::Unicode
    /// croaks "UTF-16:Partial character" when a surrogate pair straddles a
    /// chunk boundary, so the file cannot be read.
    Utf16ChunkSurrogate,
}

impl Quirk {
    /// All quirks.
    pub const ALL: &'static [Quirk] = &[
        Quirk::EntryScopedOptionsIgnored,
        Quirk::SortColumnType,
        Quirk::LabelcacheFieldKey,
        Quirk::SharedNamelists,
        Quirk::BltxmlEprintAttrs,
        Quirk::BltxmlUriEscape,
        Quirk::BltxmlRelatedoptions,
        Quirk::BltxmlNamepartInitial,
        Quirk::BltxmlSmapMatchi,
        Quirk::BltxmlSmapNodeString,
        Quirk::BltxmlXsvFields,
        Quirk::BltxmlIdsOutput,
        Quirk::BltxmlNameAnnotations,
        Quirk::BltxmlCitedAliases,
        Quirk::BltxmlSmapNewEntryNs,
        Quirk::Libxml2Interleave,
        Quirk::Utf16ChunkSurrogate,
    ];

    /// The `--fix-quirks` switch name.
    pub fn name(self) -> &'static str {
        match self {
            Quirk::EntryScopedOptionsIgnored => "entry-scoped-options-ignored",
            Quirk::SortColumnType => "sort-column-type",
            Quirk::LabelcacheFieldKey => "labelcache-field-key",
            Quirk::SharedNamelists => "shared-namelists",
            Quirk::BltxmlEprintAttrs => "bltxml-eprint-attrs",
            Quirk::BltxmlUriEscape => "bltxml-uri-escape",
            Quirk::BltxmlRelatedoptions => "bltxml-relatedoptions",
            Quirk::BltxmlNamepartInitial => "bltxml-namepart-initial",
            Quirk::BltxmlSmapMatchi => "bltxml-smap-matchi",
            Quirk::BltxmlSmapNodeString => "bltxml-smap-node-string",
            Quirk::BltxmlXsvFields => "bltxml-xsv-fields",
            Quirk::BltxmlIdsOutput => "bltxml-ids-output",
            Quirk::BltxmlNameAnnotations => "bltxml-name-annotations",
            Quirk::BltxmlCitedAliases => "bltxml-cited-aliases",
            Quirk::BltxmlSmapNewEntryNs => "bltxml-smap-new-entry-ns",
            Quirk::Libxml2Interleave => "libxml2-interleave",
            Quirk::Utf16ChunkSurrogate => "utf16-chunk-surrogate",
        }
    }

    /// Look up by switch name.
    pub fn from_name(name: &str) -> Option<Quirk> {
        Quirk::ALL.iter().copied().find(|q| q.name() == name)
    }

    fn bit(self) -> u64 {
        1 << (self as u64)
    }
}

/// The set of quirks that are switched on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quirks(u64);

impl Default for Quirks {
    /// All quirks on: biber's behaviour.
    fn default() -> Self {
        Quirks(Quirk::ALL.iter().fold(0, |a, q| a | q.bit()))
    }
}

impl Quirks {
    /// No quirks reproduced.
    pub fn none() -> Self {
        Quirks(0)
    }

    /// Is `q` reproduced?
    pub fn on(self, q: Quirk) -> bool {
        self.0 & q.bit() != 0
    }

    /// Stop reproducing `q`.
    pub fn fix(&mut self, q: Quirk) {
        self.0 &= !q.bit();
    }

    /// Parse a `--fix-quirks` value (`all` or a comma list of names).
    /// Returns the [`RETIRED`] names it ignored, each once, in order.
    pub fn apply_fix_list(&mut self, list: &str) -> Result<Vec<&'static str>, String> {
        let mut retired = Vec::new();
        for name in list.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            if name == "all" {
                *self = Quirks::none();
            } else if let Some(q) = Quirk::from_name(name) {
                self.fix(q);
            } else if let Some(&r) = RETIRED.iter().find(|&&r| r == name) {
                if !retired.contains(&r) {
                    retired.push(r);
                }
            } else {
                return Err(format!("Unknown quirk '{name}'"));
            }
        }
        Ok(retired)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retired_names_are_ignored_once() {
        let mut q = Quirks::default();
        let retired = q
            .apply_fix_list("zero-is-empty,sort-column-type, zero-is-empty,sortkey-eval")
            .unwrap();
        assert_eq!(retired, ["zero-is-empty", "sortkey-eval"]);
        assert!(!q.on(Quirk::SortColumnType));
        assert!(q.on(Quirk::SharedNamelists));
        assert!(q.apply_fix_list("bogus").is_err());
    }

    #[test]
    fn retired_names_are_not_live() {
        assert_eq!(RETIRED.len(), 33);
        for r in RETIRED {
            assert!(Quirk::from_name(r).is_none(), "{r}");
        }
    }
}
