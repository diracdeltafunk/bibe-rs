//! Reproduced biber bugs (docs/compat.md §2). Each quirk is on by default
//! (biber's behaviour) and can be switched off with `--fix-quirks`.
//!
//! Quirks whose bug biber has since fixed are retired: they are listed in
//! [`RETIRED`] and `--fix-quirks` ignores them with a warning.

/// `--fix-quirks` names of quirks retired because biber fixed the bug
/// (docs/compat.md §2), with the biber version that fixed it (bibers retired
/// them in the matching release: 2.23.0, 2.24.0).
pub const RETIRED: &[(&str, &str)] = &[
    ("blx-defaults-override-conf", "2.23"),
    ("conf-labelalphanametemplate-last", "2.23"),
    ("conf-sourcemaps-dropped", "2.23"),
    ("uniquename-base-check-global", "2.23"),
    ("duplicate-datalists", "2.23"),
    ("smap-entrytarget-source", "2.23"),
    ("smap-starnocited", "2.23"),
    ("smap-mapuniq-outside-foreach", "2.23"),
    ("sortkey-eval", "2.23"),
    ("filter-readds-sets", "2.23"),
    ("per-name-option-leak", "2.23"),
    ("zero-is-empty", "2.23"),
    ("bbl-comma-cleanup", "2.23"),
    ("rangelen-zero-digit", "2.23"),
    ("datefield-helper-mutation", "2.23"),
    ("workuniq-skipbib-token", "2.23"),
    ("uniquename-false-skips-entry", "2.23"),
    ("uniquename-minyear-visibility", "2.23"),
    ("uniquelist-minyear-double-count", "2.23"),
    ("label-global-index-zero", "2.23"),
    ("crossref-date-meta", "2.23"),
    ("xdata-name-index", "2.23"),
    ("xdata-rerefs", "2.23"),
    ("dieondatamodel-no-exit", "2.23"),
    ("clone-endyeardivision", "2.23"),
    ("perlio-encoding-split", "2.23"),
    ("bibtex-winters-typo", "2.23"),
    ("bibtex-encoding-question-mark", "2.23"),
    ("bibtex-unspecified-dates", "2.23"),
    ("bibtex-literal-annotations", "2.23"),
    ("tool-comments-last-file", "2.23"),
    ("tool-drops-preambles", "2.23"),
    ("unicode-output-nul-check", "2.23"),
    ("shared-namelists", "2.23"),
    ("utf16-chunk-surrogate", "2.23"),
    ("sort-column-type", "2.24"),
    ("labelcache-field-key", "2.24"),
];

/// A reproduced biber bug.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Quirk {
    /// BB-021 (`entry-scoped-options-ignored`): `getblxoption(undef, …)`
    /// cannot see per-entry options. biber 2.23 still reads `labelalpha`,
    /// `labeldateparts`, `labeltitle` and `labeltitleyear` this way (it fixed
    /// the work-uniqueness options, which bibers always reads per section).
    EntryScopedOptionsIgnored,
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
}

impl Quirk {
    /// All quirks.
    pub const ALL: &'static [Quirk] = &[
        Quirk::EntryScopedOptionsIgnored,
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
    ];

    /// The `--fix-quirks` switch name.
    pub fn name(self) -> &'static str {
        match self {
            Quirk::EntryScopedOptionsIgnored => "entry-scoped-options-ignored",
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
    /// Returns the [`RETIRED`] entries (name, fixed in biber) it ignored,
    /// each once, in order.
    pub fn apply_fix_list(
        &mut self,
        list: &str,
    ) -> Result<Vec<(&'static str, &'static str)>, String> {
        let mut retired = Vec::new();
        for name in list.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            if name == "all" {
                *self = Quirks::none();
            } else if let Some(q) = Quirk::from_name(name) {
                self.fix(q);
            } else if let Some(&r) = RETIRED.iter().find(|(r, _)| *r == name) {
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
            .apply_fix_list(
                "zero-is-empty,entry-scoped-options-ignored, zero-is-empty,sort-column-type",
            )
            .unwrap();
        assert_eq!(
            retired,
            [("zero-is-empty", "2.23"), ("sort-column-type", "2.24")]
        );
        assert!(!q.on(Quirk::EntryScopedOptionsIgnored));
        assert!(q.on(Quirk::Libxml2Interleave));
        assert!(q.apply_fix_list("bogus").is_err());
    }

    #[test]
    fn retired_names_are_not_live() {
        assert_eq!(RETIRED.len(), 37);
        for (r, _) in RETIRED {
            assert!(Quirk::from_name(r).is_none(), "{r}");
        }
    }
}
