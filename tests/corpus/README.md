# Differential test corpus

Every case runs an implementation (bibers, or an oracle) on fixed inputs and compares its outputs with reference outputs produced by **biber 2.23** (oracle O3, the source-built copy in `tools/oracle/`; until bibers 0.1, the goldens came from biber 2.22's TeX Live binary, O1). See `docs/PLAN.md` §6.

```
tests/corpus/
  passing.txt            # ratchet: cases bibers must pass (checked by `cargo test`)
  shared/                # data files shared by many cases (e.g. biblatex-examples.bib)
  <suite>/<case>/
    case.toml            # the case spec (below)
    *.bcf *.bib …        # inputs, copied into a fresh temp work dir for each run
    expected/            # written by `cargo xtask golden`, never by hand*
      <outputs…>         # raw oracle outputs (e.g. the .bbl)
      messages.txt       # normalised, sorted WARN/ERROR lines from the .blg
      meta.toml          # oracle, oracle version, exit code, determinism flag
```

\* Except for cases whose expectations deliberately differ from biber (see "Deviations" below).

## Suites

| Suite | Cases | Generator (`tools/corpus/`) |
|---|---|---|
| `tdata/` | biber's own `t/tdata/*.bcf` fixtures, plus command-line variants | `gen_tdata.py` |
| `biblatex-examples/` | biblatex's example documents | `gen_examples.py` |
| `styles/` | standard and contributed styles, plus an option matrix, over `biblatex-examples.bib` | `gen_styles.py` |
| `bugs/` | one reproducer per biber bug (`docs/biber-bugs.md`), recording biber's actual behaviour | `gen_bugs.py` |
| `scale/` | one 1000-entry synthetic case (bigger inputs: `gen_scale.py bench`) | `gen_scale.py` |
| `ported/` | biber's `t/*.t` assertions | (separate) |
| `bltxml/` | biblatexml data sources (DC-031): every field kind, names, dates, XDATA, aliases, cited/allkeys modes, source maps, malformed input | `gen_bltxml.py` |
| `tool/` | tool mode (`--tool`) and `--output-format=bibtex` with the `--output-*` options | `gen_tool.py` |
| `io/` | encodings (multi-byte `--output-encoding`/`--input-encoding`) and `--recodedata` (M4 io package); remote data sources are tested by `crates/bibers/tests/remote.rs` and `cargo xtask remote` (they need local servers) | `gen_io_enc.pl`, `gen_io_recodedata.sh`, `gen_io_nonchar.sh` |
| `fuzz/` | minimised reproducers of bibers bugs found by differential fuzzing (one `.bcf` template from `styles/`, `fuzz.bib`) | `cargo xtask fuzz` / `cargo xtask fuzz-min` |
| `xml/` | RELAX NG validation (`--validate-control`, `--validate-config`; valid and invalid inputs) and `--convert-control` (the `.html` is an output) | `gen_xml.py` |

See `tools/corpus/README.md` for tags and regeneration.

## case.toml

```toml
description = "one line"
source = "where the inputs came from (path in vendor/biber, TeX Live doc, generator…)"
args = ["--noconf", "doc.bcf"]          # argv after the program name; always pass --noconf
                                        # unless the case is about biber.conf (then use --configfile=x.conf)
outputs = ["doc.bbl"]                   # files compared with expected/
shared = ["biblatex-examples.bib"]      # optional: files copied from shared/
log = "doc.blg"                         # optional: defaults to first output with .blg extension
env = { ISBN_RANGE_MESSAGE = "…" }      # optional extra environment (LANG/LC_ALL are fixed by the harness)
compare = "exact"                       # or "unordered-lines" (only for oracle nondeterminism, BB-061/062)
tags = ["suite:styles", "style:apa"]    # free-form; filter with `cargo xtask corpus tag:style:apa`
allow = []                              # DC-NNN ids from docs/compat.md whose documented differences apply
requires = []                           # external programs needed (e.g. "kpsewhich"); the ratchet skips the case where one is missing
timeout_secs = 300

[[normalize]]                           # optional, repeatable: case-specific regex substitution applied to
pattern = 'loopkey:([a-z]+):[0-9A-Za-z]+'  # both sides (outputs and messages). Only for oracle nondeterminism
replace = "loopkey:$1:<MAPUNIQ>"         # that can't be avoided (e.g. $MAPUNIQ, BB-113); explain why in a comment.
```

Cases may not contain subdirectories other than `expected/`.

Exit codes: biber exits 0 on success and 2 on reported errors. Any other code means Perl died, and its value depends on `errno` (25 from the PAR binary, 255 from the source build). The harness therefore treats all codes other than 0 and 2 as one "crash" class.

## Normalisation

The same normalisation is applied to both sides before comparing (`crates/testkit/src/normalize.rs`):
- in `.bbl` files, per-name option lists are sorted (biber emits them in hash order, BB-060);
- for `.blg` files, only WARN/ERROR lines are compared, as a sorted multiset, with the work directory replaced by `<WORK>`, btparse temp-file paths replaced by `<TMPBIB>`, and Perl source locations in die messages (`at …/File/Slurper.pm line 59`, which differ between the PAR binary, the source build and machines) replaced by `at <PERLSRC> line <N>`.

## Commands

```
cargo xtask list [FILTER]                    # list cases
cargo xtask golden [FILTER]                  # (re)generate expected/ with O3, running each case twice
cargo xtask golden --check --oracle o3       # verify O3 reproduces the stored expectations
cargo xtask corpus [-v] [--keep] [FILTER]    # run bibers and compare
cargo xtask corpus --impl o1                 # sanity check: the oracle passes its own expectations
cargo xtask corpus --update-passing          # rewrite the ratchet after a full run
cargo test -p bibers --test corpus           # well-formedness + ratchet (no TeX/biber needed)
```

## Adding cases

1. Make the case directory with its inputs and `case.toml`. If the inputs come from a LaTeX document, keep the `.tex` next to the `.bcf`. One `pdflatex -draftmode` run produces the `.bcf`, and the generator scripts in `tools/corpus/` automate this.
2. `cargo xtask golden <case>`. If it reports NONDETERMINISTIC, find out why before accepting the case.
3. Commit inputs, `case.toml` and `expected/`.

## Deviations

If bibers deliberately differs from biber on a case (a `DC-NNN` entry in `docs/compat.md`), list the id in `allow` and record bibers' reviewed outputs in `expected-bibers/`. The directory has the same layout as `expected/`, and is only accepted when `allow` is non-empty. When testing bibers, `expected-bibers/` replaces `expected/`; oracle runs still use `expected/`.

```
cargo xtask bless --release <case…>   # write expected-bibers/ from a bibers run and print the diff
                                      # against biber's expected/ for review
```

Review every blessed diff against the cited `compat.md` entries: it must contain exactly the documented difference and nothing else. Where biber crashes, check the fixed behaviour another way, for example against the source-built biber (`--impl o3`) or against biber on a minimally altered input. Don't bless planned-but-unimplemented fixes: those cases stay failing until the fix lands.

## Licences

The third-party files in the corpus (TeX Live documentation sources, biblatex's examples, biber's test data) keep their own licences; [LICENSES.md](LICENSES.md) lists them, generated by `tools/corpus/corpus_licenses.py` (which also checks that files copied from TeX Live are unmodified). Regenerate it when adding cases with third-party inputs.
