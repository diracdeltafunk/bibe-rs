# Changelog

All notable changes to bibers are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [2.24.1] - unreleased

### Changed

- **ISBN range data updated to 2026-11-28** (Business-ISBN-Data 20261128.001), the data the biber 2.24 binaries bundle: plk re-tagged biber 2.24 to require a newer Business::ISBN (plk/biber#582). ISBNs from ranges assigned since February 2026 are now validated and hyphenated (`--isbn-normalise`) as biber does; bibers 2.24.0 still had biber 2.22's data from 2026-02-18. `ISBN_RANGE_MESSAGE` still overrides the built-in data.

## [2.24.0] - 2026-12-05

bibers now follows **biber 2.24** (released 2026-12-02). biber 2.24 fixes the eight bugs we reported from the 2.23 port (plk/biber#571–578), so bibers drops its own workarounds for them.

### Changed (following biber 2.24)

- **Sorting (incompatible change in biber 2.24):** `labelyear`, `labelmonth` and `labelday` sort as numbers, and in a numeric sort column the fallback items that are not numbers (e.g. the title in `\field{year}\field{title}`) sort as strings after the numbers instead of tying (plk/biber#578).
- **labelalpha:** the `varwidth`/`varwidthlist` caches depend on the data list, name parts and width options, so a second refcontext with another `labelalphanametemplatename` gets the right labels (plk/biber#577).
- **References to skipped entries:** a `related`, `crossref`, `xref` or `xdata` key pointing to an entry that was skipped (bad name) or dropped by a sourcemap is treated as missing, with biber's usual warning; the "cited and found but not created" warning no longer says "(likely due to sourcemap)" (plk/biber#571).
- **Encodings:** an unknown `--output-encoding` or `--input-encoding` is an error before the output file is created (plk/biber#572); Unicode noncharacters are written unchanged in UTF-8 output instead of as `\x{FDD0}` (plk/biber#575).
- **Tool and bibtex output:** `@preamble`s are converted by `--output-safechars`, and recoded when the output encoding can't represent them, like the entries (plk/biber#573).
- **biber.conf:** `<nolabelwidthcount>` is read (plk/biber#576).
- **Warnings:** the "uses the sorting template '…', which is not defined" warning is given for every data list that names an undefined template, not only the first (plk/biber#574).

### Fixed

- **Cited alias of a skipped entry:** citing an `ids` alias of an entry that is skipped (for example because of a bad name) crashes biber 2.24; bibers drops the citation with the usual warnings, as for the entry itself (DC-074, reported upstream as BB-202).
- Text::BibTeX name warnings for an entry reached only through a cited alias now name the data file, as biber's do.

### Removed

- Quirks `sort-column-type` and `labelcache-field-key` (biber 2.24 fixed both bugs); `--fix-quirks` ignores their names with a warning. Deliberate differences DC-073 and DC-081 are gone too: biber 2.24 behaves as bibers did.

## [2.23.0] - 2026-11-30

bibers now follows **biber 2.23** (released 2026-11-29) and is a drop-in replacement for it. Version numbers change with this release: bibers' major.minor follows biber's, so bibers 2.23.x is compatible with biber 2.23, and bibers-only fixes bump the patch number.

### Compatibility

- **Same output as biber 2.23**, apart from the deliberate differences in [docs/compat.md](docs/compat.md). Output now differs from biber 2.22 wherever biber 2.23 changed. Most of those changes are fixes for bugs we reported (plk/biber#520–567).
- **Still requires biblatex 3.22** (control file format 3.11, unchanged in biber 2.23).

### Changed (following biber 2.23)

- **BibTeX parsing follows Text::BibTeX 1.00**, which biber 2.23 requires. Its warnings and errors name the original data file and line (and the name's position), malformed input no longer crashes, entries with names that have no family part or consecutive commas are skipped with a warning, `@misc{key}` without fields and brace-less `@comment` are accepted, and corporate names keep their braces.
- **New option `--dieonwarning`** (also `<dieonwarning>` in `biber.conf`): exit 1 if there were warnings.
- **Source maps:** `$1`, `$2`, … are the groups of the first match only and `$0` is the whole match (**incompatible**, as in biber 2.23); `$MAPUNIQ` values are `mapuniq1`, `mapuniq2`, …; other step fixes.
- **Command line and config:** `-e` is short for `--input-encoding`; the old `--collate-options "key => value"` syntax is an error; a missing `--configfile` is an error; `bibjson` is no longer an output format; `<noinit>`/`<nolabel>` in `biber.conf` as documented; a `biber.conf` data model is used outside tool mode again; tool and bibtex output files replace only the last extension of the data file name.
- **Sorting:** a new Western Frisian (`fy`) tailoring; `--sortlocale` overrides sort-set locales and sets the `sortinit` locale; `UKenglish` maps to `en-GB`; verbatim list fields sort by value.
- **Processing:** many fixes to crossref and XDATA inheritance, per-name options, uniqueness, labels, sets and list filters; entries and options come out in the same deterministic order as biber 2.23.
- **Tool and bibtex output:** `@preamble`s and the comments of all data files are written; year divisions, unspecified (`XX`) dates, times, literal annotations and zeros survive a round trip.
- **Input and output encodings:** files are decoded whole, so UTF-16 input no longer fails on surrogate pairs at buffer boundaries; non-UTF-8 output is encoded piece by piece, as biber 2.23 does.
- **Crashes in biber 2.23 stay fixed in bibers:** for example a reference (`related`, `crossref`, `xref`, `xdata`) to an entry that biber 2.23 skips because of a bad name crashes biber; bibers treats the entry as missing (DC-073, found by differential fuzzing).
- **LaTeX decoding and validation:** biber 2.23's decoding fixes (`\char`, TeX specials, accents); ISBN check digits and ISMNs are validated.

### Removed

- **35 quirks** whose bugs biber 2.23 fixed: `--fix-quirks` still accepts their names for this release, ignores them and warns. They are `blx-defaults-override-conf`, `conf-labelalphanametemplate-last`, `conf-sourcemaps-dropped`, `uniquename-base-check-global`, `duplicate-datalists`, `smap-entrytarget-source`, `smap-starnocited`, `smap-mapuniq-outside-foreach`, `sortkey-eval`, `filter-readds-sets`, `per-name-option-leak`, `zero-is-empty`, `bbl-comma-cleanup`, `rangelen-zero-digit`, `datefield-helper-mutation`, `workuniq-skipbib-token`, `uniquename-false-skips-entry`, `uniquename-minyear-visibility`, `uniquelist-minyear-double-count`, `label-global-index-zero`, `crossref-date-meta`, `xdata-name-index`, `xdata-rerefs`, `dieondatamodel-no-exit`, `clone-endyeardivision`, `perlio-encoding-split`, `bibtex-winters-typo`, `bibtex-encoding-question-mark`, `bibtex-unspecified-dates`, `bibtex-literal-annotations`, `tool-comments-last-file`, `tool-drops-preambles`, `unicode-output-nul-check`, `shared-namelists`, `utf16-chunk-surrogate`.
- Remaining quirks (bugs still in biber 2.23): `entry-scoped-options-ignored` (now only `labelalpha`, `labeldateparts`, `labeltitle`, `labeltitleyear`), `sort-column-type`, `labelcache-field-key`, the biblatexml quirks and `libxml2-interleave`.

## [0.1.0] - 2026-10-24

The first release: a preview of bibers, a Rust port of biber 2.22 that runs as a drop-in replacement for it.

### Compatibility

- **Same interface and output.** bibers takes biber 2.22's command line and `biber.conf` and reads the same `.bcf`. It writes the same `.bbl`, `.blg` and other outputs, byte for byte. The exceptions are the deliberate differences listed in [docs/compat.md](docs/compat.md).
- **Requires biblatex 3.22** (control file format 3.11). Like biber 2.22, bibers stops with an error on a `.bcf` from a biblatex that needs a different biber.
- **Feature coverage.** All of biber 2.22's processing is covered:
  - sorting with Unicode::Collate 1.31's tables and every locale tailoring;
  - name, date and range handling;
  - crossref, xref, XDATA and set inheritance;
  - labels, uniqueness and extra* fields;
  - source maps with Perl-compatible regexes;
  - multiple sections and data lists;
  - transliteration;
  - tool mode and bibtex output;
  - biblatexml input and output;
  - RELAX NG validation (`--validate-control`, `--validate-config`, `--validate-bltxml`) and `--convert-control`;
  - remote `http`/`https`/`ftp` data sources;
  - every input and output encoding Perl's Encode supports, apart from the three below;
  - `--recodedata`.
- **Testing.** Verified against biber 2.22 on:
  - a 776-case corpus;
  - every TeX Live `.bib` file under 8 styles;
  - 163 real biblatex documents;
  - about 100,000 random differential tests.

### Differences from biber

- **Fixed: crashes, data loss and nondeterministic output.** Where biber crashes on valid input, loses data or produces output that varies from run to run, bibers gives the intended result or a clear ERROR (exit 2). Examples:
  - endless loops in uniqueness processing;
  - tool mode overwriting an input file that has no extension;
  - hash-order-dependent output.
- **Reproduced by default: biber bugs that silently change output.** Each sits behind a named switch; `--fix-quirks=<name>` or `--fix-quirks=all` turns on the corrected behaviour ([docs/compat.md](docs/compat.md) §2).
- **Not supported:**
  - the deprecated `bblxml` and `dot` output formats, and `bibjson`;
  - the UTF-7, gsm0338 and MIME-* encodings;
  - Perl code inside source map replacement strings;
  - a few Perl-only regex constructs, such as `\N{NAME}`, which give an ERROR naming the construct.
- **Messages:** log messages keep biber's format and texts. The location tags and some low-level error texts differ ([docs/compat.md](docs/compat.md) §5).

### Added

- `--threads N` (default: one per core). Reading, per-entry processing and `.bbl` writing run in parallel. Output and messages are identical for every thread count.
- `--fix-quirks` (see above).

### Performance

Measured on an Apple M3 (8 cores):
- about 120× faster than biber on a 100-entry document (12 ms against 1.5 s);
- about 100× faster on large bibliographies (17,000 entries: 0.7 s against 71 s);
- up to 5,000× faster on cases where biber's processing is quadratic or cubic;
- `bibers --version` takes about 2 ms.

### Distribution

- Static binaries for macOS (universal), Linux (x86_64 and aarch64, musl) and Windows (x86_64), with SHA-256 checksums. The binaries are not code-signed.
- Building from source needs Rust 1.88 or later.

[0.1.0]: https://github.com/diracdeltafunk/bibe-rs/releases/tag/v0.1.0
[2.23.0]: https://github.com/diracdeltafunk/bibe-rs/releases/tag/v2.23.0
[2.24.0]: https://github.com/diracdeltafunk/bibe-rs/releases/tag/v2.24.0
[2.24.1]: https://github.com/diracdeltafunk/bibe-rs/releases/tag/v2.24.1
