# Behavioural differences between bibers and biber

This is the authoritative list of every way **bibers** behaves differently from **biber 2.22** (the reference, `vendor/biber` @ `v2.22`). It also serves as the "clearly document how it differs from the Standard Version" record required by §4 of the Artistic License 2.0.

**Rules**
1. Any observable difference from biber 2.22 must have an entry here *before* it is merged: `.bbl` content, other output files, `.blg`/stdout/stderr messages, exit codes, CLI behaviour, or file side effects. Performance is the exception.
2. Each entry gets a stable id `DC-NNN`. Code that implements a difference cites the id in a comment. The differential-test harness allow-list is keyed by these ids, so an unexplained diff against biber is always a test failure.
3. If the difference comes from a biber bug, link its `BB-NNN` entry in [biber-bugs.md](biber-bugs.md).
4. *Status* is one of: **planned** (decided, not implemented), **implemented**, **future** (an idea, not scheduled), or **withdrawn** (kept for history).

**Default policy** (PLAN.md §6.4, §10): bibers reproduces biber's logic, *including* bugs that silently affect output. Each reproduced bug sits behind a named `Quirk` switch (§2), so the default output matches biber. Crashes, data loss and nondeterminism are always fixed (§1). Deprecated features are dropped (§3).

---

## 1. Always-on differences (biber bugs we never reproduce)

### 1a. Crashes on valid input

Biber dies with a Perl error and usually leaves an empty `.bbl`. bibers produces the intended output, or a proper `ERROR` with exit code 2.

| Id | biber behaviour | bibers behaviour | Bug | Status |
|---|---|---|---|---|
| DC-001 | `uniquelist` crashes when a labelname family name is literally `final` | Processes normally (name keys can't collide with internal bookkeeping) | BB-001 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-002 | Several macros in one `@string{a="x", b="y"}` → fatal syntax error | All macros defined, as in BibTeX | BB-002 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-003 | A field whose LaTeX decoding leaves unbalanced braces breaks the second parse of the `.bib` (fatal syntax error, the next entry is swallowed). biber 2.23 no longer decodes `\char"7B`/`\char123` (BB-003 fixed) and the built-in recode data decodes no brace, so this needs a `--recodedata` file that maps a macro to `{` or `}` | Such a field is kept undecoded (the macro reaches the `.bbl`, where LaTeX typesets it); parsing continues normally | BB-003 | implemented (fetch) |
| DC-004 | A regex metacharacter in `presort` (e.g. `a(b`) → fatal | `presort` is treated as a literal string | BB-004 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-005 | biber.conf `<noinit>`/`<nolabel>` in the documented form → crash; `<sortinclusion>` alone → crash | Parsed as documented | BB-005, BB-006 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-006 | A section with citations but no data sources (while other sections have some) → crash | Warns that keys were not found, as for any missing key | BB-007 | resolved in biber 2.23 (bibers 2.23.0 follows biber: the section gets its `\refsection` block with the `\missing` keys) |
| DC-007 | `--output-fieldcase=Upper` (non-lowercase value) → crash; an invalid `output_fieldcase` in biber.conf → crash | Value accepted case-insensitively; an invalid config-file value gives an ERROR, exit 2 | BB-008, BB-159 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-008 | `-c ignoreChar=…` and other construction-only collation options → crash in biber 2.22; biber 2.23 applies them when it creates the collator | `entry` is applied when the collator is constructed, as in biber 2.23; the other construction-only options (`ignoreChar`, `undefChar`, `suppress`, `rewrite`, …) are not implemented by bibers' collator and give an ERROR naming the option, exit 2 | BB-010 | implemented (sort; partial) |
| DC-009 | Packaged binary dies for ja/ko/zh sort locales | Supported | BB-011 | implemented (ucollate; identical to the source-built biber) |
| DC-024 | `-c level=5` (out-of-range collation level) crashes with out-of-memory, leaving an empty `.bbl` | ERROR naming the invalid option value, exit 2 (`Invalid collation options: …`, as biber 2.23) | BB-120 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-038 | An invalid user regex in a sourcemap makes Perl die ("Unmatched ( in regex", …) | ERROR naming the map step and the regex, exit 2 | — | implemented (sourcemap) |
| DC-029 | btparse-level crashes and process exits on malformed input (BB-123, 125, 126, 127, 128): SEGV, abort, exit, mangled error text | Text::BibTeX 1.00's diagnostics | BB-123, 125–128 | resolved in biber 2.23 (bibers 2.23.0 follows biber): Text::BibTeX 1.00 has no crashes |
| DC-035 | `--isbn10` on a 979-prefix ISBN crashes | ISBN left in its ISBN-13 form, with a WARN | BB-130 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-065 | biblatexml input and output crash on: unparseable dates, fields without a biblatexml handler, malformed XML, a namespace not bound to `bltx`, invalid map XPaths or node names, several map steps (`per_type`, `map_notfield`, `map_matches`, `map_null`, `map_entry_null`, `map_entry_clone`), cited keys containing `'`, unresolved range XDATA references in output, a data file that exists but can't be read | Intended behaviour (warning, field ignored, step performed, reference written), or an ERROR naming the file, exit 2 | BB-176…181, 185 | implemented (bltxml) |
| DC-069 | Writing the output to stdout (`-O -`) into a closed pipe: biber dies of SIGPIPE ("Caught a SIGPIPE", exit 25) | ERROR `Cannot write output file '-': Broken pipe`, exit 2; any other write failure on stdout is reported the same way | — | implemented |
| DC-071 | A user regex option (`xsvsep`, `noinit`, `nolabel`, `nolabelwidthcount`, `nonamestring`, `nosort`) that perl can't compile makes biber die | Every such option is compiled before processing; one that can't be (invalid, or a Perl-only construct PCRE2 can't run, DC-036) is an ERROR naming the option and pattern, exit 2 | — | implemented |
| DC-058 | An unknown `--output-encoding` crashes ("Unknown encoding", empty output, exit 25) | ERROR, exit 2 | BB-165 | implemented (io) |
| DC-059 | A missing or unparsable `--recodedata` file dies without naming it | ERROR naming the file, exit 2 | BB-167 | implemented (io) |
| DC-060 | ISO-2022 input with 8-bit bytes or an unknown escape sequence makes biber hang forever | ERROR naming the file | BB-166 | resolved in biber 2.23 (bibers 2.23.0 follows biber): data files are decoded whole (`invalid data at byte N`; see DC-046) |
| DC-073 | biber 2.23 crashes (`Can't call method "get_field" on an undefined value`, no `.bbl`) when a cited entry refers (`related`, `crossref`, `xref`, `xdata`) to an entry it skipped because of a bad name | The skipped entry is treated as missing: the name WARNs, then the citing entry is written without it | BB-201 | resolved in biber 2.24 (bibers 2.24.0 follows biber) |
| DC-074 | biber 2.24 crashes (`Can't call method "get_field" on an undefined value` in `get_dependents`, exit 60, no `.bbl`) when a cited key is an `ids` alias of an entry it skips because of a bad name: the alias stays cited without an entry | The alias is dropped like any entry found but not created (the same warnings, exit 0); the patch proposed upstream does the same | BB-202 | implemented (fetch) |

### 1b. Data loss

| Id | biber behaviour | bibers behaviour | Bug | Status |
|---|---|---|---|---|
| DC-010 | Tool mode with biblatexml input lacking a known extension overwrites the input file with the generated `.rng` schema | Schema file name always differs from the input | BB-012 | implemented (bltxml) |
| DC-011 | Tool mode on an input file with no extension overwrites the input with the output; with a dotted directory (`my.dir/refs`) the output lands in the current directory as `my_bibertool.bib` | Output named `<input>_bibertool.bib` next to the input | BB-013, BB-160 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-012 | The `.bbl` is truncated before processing, so any error leaves a 0-byte `.bbl` | *Undecided:* keep biber's behaviour if latexmk/biblatex rely on it (an empty `.bbl` forces a rerun); otherwise write to a temp file and rename on success. Decide in M2 with the latexmk smoke test. | BB-014 | open |

### 1c. Nondeterministic output

Biber's output varies between identical runs because of Perl hash ordering. bibers always emits **one fixed order that is among biber's possible outputs**, so the differential harness only needs order-insensitive comparison at these spots.

| Id | Where | bibers order | Bug | Status |
|---|---|---|---|---|
| DC-013 | Per-name / per-namelist option lists in `\name{…}{n}{<opts>}` and `{{<opts>}{%` | Option name order, as biber 2.23 | BB-060 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-014 | Order in which mincrossrefs/minxrefs-promoted entries are added (visible with `sorting=none` or sort ties) | Key order, as biber 2.23 | BB-061 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-015 | Order of dynamic sets under `\nocite{*}` | `.bcf` declaration order, as biber 2.23 (order of definition) | BB-062 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-016 | Order of deferred WARN messages in `.blg`/stdout | Emission order (deterministic) | BB-065 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-017 | Which cycle (and in which order its two keys) is named in the fatal "Circular XDATA inheritance" error, and which warnings come before it | Entries are resolved in key order, as biber 2.23 (`tdata/xdata`) | BB-112 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-037 | Order in which entries created by sourcemap (bibtex and biblatexml) `entry_new`/`entry_clone` steps are instantiated (`%newentries` hash order) | Creation order | — | implemented (sourcemap) |
| DC-039 | Sort keys of verbatim/URI *list* fields: biber's `_sort_verbatim` stringifies the array reference (`ARRAY(0x…)`, a memory address), so these entries sort arbitrarily | Sorted by their items (`_sort_list_verbatim`), as biber 2.23. Still different: a list field used in a labelalpha template stringifies as `ARRAY(0x…)` in biber; bibers uses the fixed string `ARRAY` | BB-135 | sorting resolved in biber 2.23 (bibers 2.23.0 follows biber); labelalpha placeholder implemented (labelalpha) |
| DC-047 | Order in which entries are created under `\nocite{*}` (hash order in biber) | `.bib` file order, as biber 2.23 | — | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-048 | When a name list is used as `labeltitle` (e.g. chicago's per-type labeltitlespec), biber's extratitle/extratitleyear/uniquetitle/uniquework keys contain the stringified object address `Biber::Entry::Names=HASH(0x…)` | The name list's full hash, as biber 2.23 (`_labeltitle_string`) | BB-146 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-053 | Output for granular XDATA references when an entry lists the same XDATA key twice depends on Perl hash order in biber | Entries resolved in key order, each XDATA entry once, as biber 2.23 | BB-151 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-018 | `$MAPUNIQ` values in sourcemaps (time-based in biber, so the `.bbl` differs on every run) | Deterministic values (before 2.23.0: `base62(10^16 + n)` for the n-th `$MAPUNIQ` of a run); now `mapuniq<n>`, as biber 2.23. | BB-113 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-054 | The options in the `OPTIONS` field of tool/bibtex output are in Perl hash order | Sorted by option name | BB-162 | resolved in biber 2.23 (bibers 2.23.0 follows biber: both sort them by name) |
| DC-066 | The generated biblatexml `.rng` schema and the option attributes of biblatexml output are in Perl hash order | `.rng`: entry types in data-model declaration order, field and data types sorted; option attributes in `.bcf` declaration order, per-entry options sorted | BB-188 | implemented (bltxml) |

### 1d. Unavoidable representation differences

| Id | biber behaviour | bibers behaviour | Bug | Status |
|---|---|---|---|---|
| DC-019 | `\char` with a surrogate (U+D800–DFFF) or a value above U+10FFFF yields that raw code point (invalid as UTF-8 text) | U+FFFD | — | resolved in biber 2.23 (bibers 2.23.0 follows biber): such a `\char` is left alone |
| DC-061 | Lax `utf8` input keeps surrogates and values above U+10FFFF as Perl-internal characters | Decoded to U+FFFD (as DC-019) | — | implemented (io) |
| DC-062 | Remote fetching (LWP) sends `TE`/`Connection: TE` headers and may receive compressed transfers; FTP reads `~/.netrc` | No `TE` headers (only the server can see this); FTP ignores `~/.netrc` | — | implemented (io) |
| DC-063 | HTTPS trusts biber's bundled Mozilla::CA; with `--ssl-nointernalca`, IO::Socket::SSL's system defaults | `webpki-roots` (Mozilla's list, possibly a slightly different version); with `--ssl-nointernalca`, `SSL_CERT_FILE`, `SSL_CERT_DIR`, then `/etc/ssl/cert.pem` (an approximation of IO::Socket::SSL's defaults) | — | implemented (io) |

### 1e. CLI and file-handling fixes

| Id | biber behaviour | bibers behaviour | Bug | Status |
|---|---|---|---|---|
| DC-025 | Non-tool `--output-format=bibtex` names its output by stripping from the first `.` in the *whole path* (`./t1` → `_biber.bib`; `sub.dir/t1` → `sub_biber.bib`) | `<bcf-stem>_biber.bib` next to the `.bcf` (or in `--output-directory`) | BB-068 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-026 | `-O -` leaves an empty file named `-` (and with `--output-directory` writes `<dir>/-` instead of stdout) | Writes to stdout; no stray file | BB-069 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-027 | With `--nodieonerror`, a missing control file cascades into a libxml crash | Stops after the "Cannot find control file" error, exit 2 | BB-071 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-080 | Outside tool mode, `--output-format=biblatexml` with `--nodieonerror` reports "output_format option 'biblatexml' only makes sense in tool mode (--tool)", carries on without an output file and dies writing it | Stops after the error, exit 2 | BB-210 | implemented (CLI) |
| DC-081 | Outside tool mode, an `--output-encoding` perl's Encode doesn't know (e.g. `gb18030` without Encode::HanExtra) makes biber die opening the output (`Can't call method "name" on an undefined value at …/Biber/Utils.pm line 1627`), before the `.bcf` is read; no `.bbl` is written | The error biber gives for it in tool mode, `Unknown encoding '…' for option 'output_encoding'` (when the `.bcf` has been read), exit 2; the `.bbl` is left empty (it is truncated before the `.bcf` is read, DC-012) | BB-212 | resolved in biber 2.24 (bibers 2.24.0 follows biber) |
| DC-028 | `--fix-quirks` doesn't exist | Accepted only when spelt in full, so it never makes biber's abbreviations of other options ambiguous | — | implemented |
| DC-070 | Datasource globbing (`--glob-datasources`, `\addbibresource[glob]`) expands `~user` from the password database | `~user` is left unexpanded (`~` and `~/…` use `$HOME`, as biber); everything else follows perl's `csh_glob` exactly (quoting, escapes, braces, sorting) | — | implemented |

## 2. Reproduced biber bugs (Quirk switches)

These are **not** differences by default: bibers reproduces biber's output. Each can be switched off with `--fix-quirks=<name>[,<name>…]` (or `--fix-quirks=all`), and the fixed behaviour is then a documented difference. Switch names are provisional until implemented.

| Quirk (switch) | Reproduced biber behaviour | Behaviour with the quirk fixed | Bug | Status |
|---|---|---|---|---|
| `entry-scoped-options-ignored` | Per-entry `labelalpha`, `labeldateparts`, `labeltitle` and `labeltitleyear` are ignored (biber 2.23 still reads them with `getblxoption(undef, …)`; it fixed `singletitle`, `uniquetitle`, `uniquebaretitle`, `uniquework` and `uniqueprimaryauthor`, which bibers 2.23.0 always honours) | Honoured | BB-021 | implemented |
| `bltxml-eprint-attrs` | biblatexml `eprint` type/class attributes are ignored | Read | BB-050 | implemented |
| `bltxml-uri-escape` | biblatexml URIs are percent-escaped from NFD text, `urlraw` too | Escaped as for bibtex input | BB-051 | implemented |
| `bltxml-namepart-initial` | A namepart's `initial` attribute is read from the `name` element | Read from the namepart | BB-170 | implemented |
| `bltxml-relatedoptions` | `relatedoptions` is always empty (read from a non-existent attribute) | Read from `options` | BB-171 | implemented |
| `bltxml-smap-matchi` | biblatexml map `matchi`/`notmatchi` without replacement are case-sensitive, `notmatchi` not negated | Case-insensitive, negated | BB-172 | implemented |
| `bltxml-smap-node-string` | Mapping to a new field stores the serialised XML of the source node | Stores its text | BB-173 | implemented |
| `bltxml-cited-aliases` | Cited-key mode ignores `<bltx:ids>` aliases ("I didn't find a database entry") | Aliases resolved as in allkeys mode | BB-174 | implemented |
| `bltxml-smap-new-entry-ns` | Map steps never set fields on `map_entry_new` entries (and an XPath error is printed) | Fields set | BB-175 | implemented |
| `bltxml-xsv-fields` | biblatexml output omits xsv fields (`keywords`, `related`, …) | Written | BB-182 | implemented |
| `bltxml-ids-output` | biblatexml output writes aliases as `<ids><list><item>`, which the reader ignores | `<ids><key>`, as the reader expects | BB-183 | implemented |
| `bltxml-name-annotations` | biblatexml output never writes name/name-part annotations | Written | BB-187 | implemented |
| `libxml2-interleave` | `--validate-bltxml` rejects some valid documents whose interleave operands are themselves interleaves (libxml2 2.9 bug) | Validated per the RELAX NG spec | libxml2 (see biber-bugs.md, "Not bugs") | implemented |
| *(more to be added as porting proceeds: every reproduced bug gets a row)* | | | | |

The 35 quirks whose bugs biber 2.23 fixed were retired in bibers 2.23.0, and bibers now always behaves as biber 2.23 does: `blx-defaults-override-conf`, `conf-labelalphanametemplate-last`, `conf-sourcemaps-dropped`, `uniquename-base-check-global`, `duplicate-datalists`, `smap-entrytarget-source`, `smap-starnocited`, `smap-mapuniq-outside-foreach`, `sortkey-eval`, `filter-readds-sets`, `per-name-option-leak`, `zero-is-empty`, `bbl-comma-cleanup`, `rangelen-zero-digit`, `datefield-helper-mutation`, `workuniq-skipbib-token`, `uniquename-false-skips-entry`, `uniquename-minyear-visibility`, `uniquelist-minyear-double-count`, `label-global-index-zero`, `crossref-date-meta`, `xdata-name-index`, `xdata-rerefs`, `dieondatamodel-no-exit`, `clone-endyeardivision`, `perlio-encoding-split`, `bibtex-winters-typo`, `bibtex-encoding-question-mark`, `bibtex-unspecified-dates`, `bibtex-literal-annotations`, `tool-comments-last-file`, `tool-drops-preambles`, `unicode-output-nul-check`, `shared-namelists`. `--fix-quirks` still accepts these names and ignores them with a warning. `utf16-chunk-surrogate` (BB-168) was retired the same way in bibers 2.23.0: biber 2.23 reads data files whole. Two more were retired in bibers 2.24.0, when biber 2.24 fixed them: `sort-column-type` (BB-042) and `labelcache-field-key` (BB-094); `--fix-quirks` ignores their names the same way.

Some silent biber behaviours are judged to be design decisions rather than bugs and are reproduced with no switch. Examples: the btparse name-splitting rules, and noncharacters written as `\x{FDD0}` (BB-200). They are listed in biber-bugs.md but not here.

## 3. Dropped features

| Id | Feature | bibers behaviour | Status |
|---|---|---|---|
| DC-020 | `--output-format=bblxml` (deprecated upstream) | Error: unsupported output format, exit 2 | implemented |
| DC-021 | `--output-format=dot`, `--dot-include` (deprecated upstream) | Error: unsupported output format, exit 2 | implemented |
| DC-022 | `--output-format=bibjson` (accepted but unimplemented upstream) | Error: unsupported output format, exit 2 | resolved in biber 2.23 (bibers 2.23.0 follows biber): biber 2.23 removed the format, and both reject it as an unknown output format |
| DC-023 | Perl code in sourcemap replacement strings (`@{[ … ]}`, `${\ … }`). biber evaluates these in a Safe compartment. | Not executed: bibers treats such a replacement as one that fails to evaluate, as biber 2.23 does for a syntax error or for code its Safe compartment refuses (such as `$+{name}`): every match is left unchanged, with one `Cannot use sourcemap replacement '…' for '…', leaving it unchanged: <reason>` warning per match. The reason is bibers' own text, not perl's eval error (which names an `(eval N)` counter). Plain interpolation (`$1`, `\u`, `\L…\E`, escapes) is fully supported. | implemented (sourcemap) |
| DC-036 | User regexes (sourcemaps, `noinit`/`nosort`/`nolabel`/`nonamestring`, `xsvsep`) are Perl regexes | Run on PCRE2 behind a Perl-syntax translation layer. A few Perl-only constructs are unsupported and give an ERROR naming the construct: `\N{NAME}` (named characters; `\N{U+…}` works), `\b{gcb}`/`\b{wb}`-style boundaries, `/i` multi-character case folds (ß ↔ ss), `$<`/`$(` in replacements. Verified on 17,933 Perl-vs-PCRE2 differential cases. | implemented (perl-compat) |

## 4. Temporarily unsupported

bibers exits with a clear "not supported" ERROR (exit 2) instead of silently doing something different. Each row is deleted when the feature lands.

| Id | Feature | Status |
|---|---|---|
| DC-034 | `UTF-7`, `gsm0338` and the `MIME-*` encodings (as input or output encoding; every other encoding Perl Encode supports is implemented, verified over all of Unicode against Encode 3.21) | deferred: ERROR naming the encoding |

## 5. Cosmetic differences in logs and messages

The `.blg` keeps biber's line format (`[ms] location> LEVEL - message`) and message texts, because latexmk, arara and editors parse them. These parts necessarily differ:

| Id | biber | bibers | Status |
|---|---|---|---|
| DC-040 | `This is Biber 2.22` banner; `--version` prints `biber version: 2.22` | `This is bibers <version> (biber 2.22 compatible)`; `--version` prints `bibers version: <version> (biber 2.22 compatible)`. *Check latexmk/arara don't parse these.* | implemented |
| DC-041 | Location tag `Biber.pm:4487>` (Perl file:line) | A Rust module/location tag. The format is kept and the contents are not meaningful across implementations. | implemented |
| DC-042 | btparse diagnostics and the "Invalid or undefined BibTeX entry key in file '…'" warning name a temp file (`<md5>_<pid>.utf8`) and use pass-2 line numbers | Name the user's `.bib` file and its real line numbers | BB-076 | resolved in biber 2.23 (bibers 2.23.0 follows biber) |
| DC-043 | `INFO` lines specific to biber internals (PAR cache, Perl modules, …) | Omitted or replaced | implemented (not printed) |
| DC-044 | `--debug`/`--trace` output (Perl data dumps) | Different content. | implemented |
| DC-046 | Error text for undecodable bytes in a data file: Perl's `Encode` message with perl's location, e.g. `utf8 "\xA6" does not map to Unicode at …/Utils.pm line 189.` | The same message without ` at FILE line N.`; for ISO-2022 input stopped by an unknown escape sequence, `invalid data at byte N` names the start of the escape sequence, not necessarily the byte Encode stopped at | implemented (fetch) |
| DC-072 | With a non-UTF-8 `--output-encoding`, every character the encoding can't represent is written as `\x{XXXX}` and also gives a raw Perl warning on stderr, `"\x{ff76}" does not map to cp936 at …/Biber/Utils.pm line 1605.`, once per occurrence (biber 2.22 too, from its PerlIO layer; not in the `.blg`) | The characters are written the same way; no stderr warnings | implemented (output) |
| DC-067 | Messages for the biblatexml crashes of DC-065 | bibers' own WARN/ERROR texts (biber dies with a Perl or libxml2 error). Also: a `literal` annotation attribute is kept as a flag, so values other than 0/1 are written back as `1` | implemented |
| DC-064 | Network errors: LWP/IO::Socket::SSL message texts | The OS's text for low-level errors (identical on macOS for refused connections and DNS failures); TLS errors other than "certificate verify failed" and "hostname verification failed" are worded differently. Read-error texts also lack Perl's ` at FILE line N.` (extends DC-046) | implemented |
| DC-055 | `--tool-config` prints the path of the installed biber-tool.conf | Prints the built-in biber-tool.conf itself, exit 0 (bibers has no data directory) | implemented |
| DC-056 | Validation messages name the installed schema (`…/Biber/bcf.rng`, a PAR temp path) | Name the built-in one, `(built-in)/bcf.rng` / `(built-in)/config.rng` | implemented |
| DC-057 | On a validation failure, `--debug` dumps libxml2's error object as a Perl structure | One DEBUG line per error in xmllint's format (`file:line: element X: Relax-NG validity error : …`) with bibers' own message texts; the INFO/ERROR lines and exit codes are biber's | implemented |

## 6. Extensions (things bibers adds)

| Id | Extension | Status |
|---|---|---|
| DC-050 | `--fix-quirks=<name>[,<name>…]` (or `=all`) option (§2): switch off reproduced biber bugs | implemented |
| DC-051 | `--compat=2.22`: pin quirk defaults to a biber version, once upstream fixes change them | **dropped** (2026-11-29, PLAN §10 decision 11): bibers follows the latest biber; quirks whose bugs biber 2.23 fixed were retired instead |
| DC-052 | The uniquename/uniquelist iteration has no bound in biber, and in biber 2.22 some inputs made it loop forever (BB-149; biber 2.23 terminates on the known reproducers) | Capped at 1,000 passes (real data converges in 2–3); hitting the cap emits a WARN naming the list and section. No known input reaches the cap with biber 2.23's logic: a safety net | BB-149 | implemented (uniqueness) |
| DC-068 | `--threads N` (bibers only; accepted only when spelt in full, like `--fix-quirks`): worker threads for the per-entry work of data reading (BibTeX parsing and LaTeX decoding, source maps without entry creation or `$MAPUNIQ`, field handlers), the per-entry list phases (name strings, visibility, name hashes, sort keys, static label steps) and `.bbl` rendering. Default (or `0`): `$BIBERS_THREADS` if set, else the number of cores; `1` is fully serial. Loops over fewer than 64 items stay serial (`$BIBERS_PAR_MIN_ITEMS`). Output, log messages and their order, warnings and exit codes are identical for every thread count (checked on the whole corpus, the benchmarks and all TeX Live `.bib` files); peak memory is somewhat higher with threads (per-thread allocator heaps). `$BIBERS_TIMINGS=1` prints per-phase wall times to stderr (a development aid). | implemented |
