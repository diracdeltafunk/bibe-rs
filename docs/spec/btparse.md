# Text::BibTeX 1.00 as biber 2.23 sees it — specification

Status: v2 (2026-11-30), for Text::BibTeX 1.00 (required by biber 2.23).
v1 (2026-10-03) described Text::BibTeX 0.91 and biber 2.22; its rules are
in the git history. Normative input for `crates/btparse`.

This document specifies the observable behaviour of Text::BibTeX's C
library (btparse) for everything biber 2.23 uses. It was written
**clean-room** (PLAN §9, decision #8): from Text::BibTeX's POD, from biber's
own (Artistic-2.0) Perl code, and from black-box experiments run against the
O3 oracle. No btparse source, grammar or C documentation was consulted.

Every rule cites the experiment(s) that establish it:

| Cite | Where |
|---|---|
| `V-nnn`, `L-nnn`, `M-Pn-XX`, `N-nnn`, `R-nnn`, `P-nnn`, `T-nnn`, `C-XX`, `U-1`, `W-nnn` | `### ID` blocks in `tools/oracle/probes/btparse/cases/*.txt` (parse experiments; `W-nnn`, in `tb100.txt`, were added for 1.00) |
| `names:n`, `names2:n`, `names3:n`, `split_list:n`, `split_list2:n` | line *n* of the corresponding `cases/*.txt` |
| `enum_commas`, `enum_tabs`, `scan_lower`, `namewarn` | `tools/oracle/probes/btparse/{enum_commas,enum_tabs,scan_lower,probe_namewarn}.pl` |
| `fuzz` | random differential runs (`gen.pl` + `vectors.pl`, §11) |

All experiments are replayed by `cargo test -p btparse --test spec_cases`
against oracle output recorded in `crates/btparse/tests/data/spec_cases.jsonl`
(regenerate: `cases2req.pl | vectors.pl`). Interactive probing:
`tools/oracle/probes/btparse/bt {cases|parse|list D|name|show} < input`.

Terminology: *diag* = one `Text::BibTeX::Error` object (§8); *LA* = the
parser's one-token lookahead; an *@-name* is a NAME or NUMBER token
starting with `@` read inside an entry (§3.3).

---

## 1. How biber drives Text::BibTeX

(From `lib/Biber.pm`, `lib/Biber/Input/file/bibtex.pm`, biber 2.23.)

1. **Macros.** Before reading data sources of each section biber does
   `delete_all_macros` if `--clrmacros`, then (unless `--nostdmacros`)
   `delete_macro(m); add_macro_text(m, n)` for `jan`..`dec` → `"1"`..`"12"`.
   Text::BibTeX itself defines `jan`..`dec` → `January`..`December` when
   loaded. After pass 1 of each file biber re-adds the month macros with
   `add_macro_text` (overriding any `@string{jan=...}` read in pass 1; the
   override warnings are filtered). The macro table is process-global and
   accumulates across files and sections (§4.4).
2. **Files.** Each `.bib` is read whole and decoded with `decode($enc,
   $bytes, FB_CROAK)` (`ascii` is read as UTF-8), NFD-normalised,
   BOM-stripped, `\R`→`\n`, written to a temp file and read with
   `Text::BibTeX::File->open($f, {binmode=>'utf-8', normalization=>'NFD',
   filename=>$datasource})`: diagnostics name the data source, not the temp
   file. Pass 1 (`parse_decode`) re-serialises every entry with LaTeX-decoded
   values, keeping every entry and field on its original line (§9); pass 2
   (`cache_data`) parses that text, so its diagnostics carry the original
   line numbers.
3. **Accessors used:** `metatype`, `type`, `key`, `fieldlist`, `get($f)`,
   `line` (entry start line) and `line($f)` (the field's line, §4.5),
   `filename`, `value` (preamble/comment), `parse_ok` (pass 2 only: a false
   value gives `Entry KEY does not parse correctly` and the entry is skipped).
4. **Diagnostics.** biber sets `$Text::BibTeX::Error::Handler` for the whole
   of `extract_entries` and collects the error objects; afterwards those
   whose message starts with `overriding existing definition of macro` are
   dropped, severity `error` becomes `biber_error("BibTeX subsystem: " .
   $err->as_string)` (fatal at the end unless `--nodieonerror`), severity
   `warning` a `biber_warn(...)`; `notify` is ignored and `fatal` (misuse of
   the library) is an immediate error. This does not depend on `--debug`.
5. **Lists and names.** `split_list(NFC($value), $sep, $entry->filename,
   $entry->line($field), 'name' | 'list item', {binmode=>'utf-8',
   normalization=>'NFD'})` with `namesep`/`listsep`; names:
   `Text::BibTeX::Name->new({...NFD}, NFC($name), $entry->filename,
   $entry->line($field), $i + 1)` after biber's own sanitising (trim both
   ends, `\s+|\\\s` → space, `{{+X}+}` → `{X}`), then `format` with four
   single-part formats (`l`,`f`,`v`,`j`), each with `set_options(PART, 0,
   BTJ_MAYTIE, BTJ_NOTHING)` (§7).
6. **No crashes.** Text::BibTeX 1.00 never writes to stderr, exits or
   aborts: every case where 0.91 crashed (SEGV on names, abort on NUL bytes,
   `exit` on `@misc"x"`) is now an ordinary diagnostic.

The crate does no Unicode normalisation: biber feeds Text::BibTeX NFD text
for files and NFC text for `split_list`/names; callers do the same.

---

## 2. Lexical structure

Input is a UTF-8 string. All syntactically significant characters are ASCII.
Lines are counted from 1; the counter advances at every `\n`.

### 2.1 Lexer modes

| Mode | Entered | Meaning |
|---|---|---|
| Top | at start; after an entry-closing `}`/`)` in InEntry; after a comment body; when the parser skips to the next `@` (§3.3) | between entries |
| AfterAt | after `@` in Top | expecting the entry type |
| AfterType | after a NAME in AfterAt | expecting `{`/`(` |
| InEntry | after `{`/`(` in AfterType (non-comment) | entry body |

### 2.2 Tokens outside Top mode

| Input | Token / effect |
|---|---|
| maximal run of *name bytes* | NAME, or NUMBER if all ASCII digits (V-004, V-005: `1999a` is a NAME). In AfterAt a NAME switches to AfterType and fixes the *metatype* (§2.4); a NUMBER does not (N-008) |
| `=` `#` `,` | EQUALS, HASH, COMMA |
| `{` in AfterType | ENTRY_OPEN → InEntry (comment entries: §2.5) |
| `{` in InEntry | a braced STRING (§2.6) |
| `(` in AfterType | ENTRY_OPEN → InEntry |
| `{` or `(` in AfterAt, `(` in InEntry | warning `"X" in strange place -- should get a syntax error`, token ENTRY_OPEN, mode unchanged (M-P1-LB, L-020, N-008) |
| `}` or `)` in InEntry | ENTRY_CLOSE → Top; if it does not match the opener: warning `entry started with "{", but ends with ")"` (V-022, W-016) |
| `}` or `)` in AfterAt/AfterType | warning `"}" in strange place -- should get a syntax error`, token ENTRY_CLOSE, mode unchanged (M-P1-RB, M-P8-AT) |
| `"` in InEntry | a quoted STRING (§2.6) |
| `"` in AfterAt / AfterType (non-comment) | warning `start of string seen at weird place`, then a quoted STRING (M-P1-DQ, N-007) |
| `"` in AfterType of a comment | error `comment entries must be delimited by either braces or parentheses`, a token printed as `"`, mode → Top (M-P12-DQ) |
| `%` | comment to end of line, `\n` included, or to the end of the input (V-028, V-030) |
| invalid character: `'`, `\`, ASCII controls other than `\t\n\r` (incl. VT, FF, NUL), DEL | warning `invalid token (text was 'C')` for `'` and `\`, `invalid token (character \xNN)` (upper-case hex) for the others; the character alone is skipped and ends the token before it (C-01..C-7F, L-014, L-015, W-023) |

*Name bytes* are all bytes except whitespace, ASCII controls, DEL and
`" # % ' ( ) , = { } \`. `@` is a name byte outside Top mode (L-021 `@@misc`
→ type `@misc`, L-023, W-001), but see §3.3 for @-names.

### 2.3 Top mode

| Input | Effect |
|---|---|
| `@` | if the junk counter is > 0: warning `N characters of junk seen at toplevel` (line = the `@`'s; N-003) and reset; token AT, mode → AfterAt |
| whitespace (incl. `\t`) | skipped, not junk (T-008, L-009) |
| `%` not directly after a junk character, with a `\n` somewhere after it | comment to end of line (V-029: a `%` comment hides an `@` on its line; W-020) |
| any other character, `%` directly after a junk character (T-007: `2020% x` is 6), a `%` with no `\n` after it (T-005, T-011, V-029, W-019) | junk: counter += 1 per **character** (N-009, W-021: `äöü` = 3); invalid characters are junk too, silently (W-022) |
| NUL | warning `invalid UTF-8 byte sequence (replaced with U+FFFD)`, and one junk character (Z-002) |
| end of input | EOF; pending junk is never reported (L-010) |

### 2.4 Entry types

The type is the NAME after `@` (whitespace and `%` comments allowed between,
V-048), lower-cased character by character with Unicode's (context-free)
lower case, like Perl's `lc` (`ÉTUDE` → `étude`, `ΑΣ` → `ασ`: no final
sigma; W-027). Metatype: `comment`, `preamble`, `string` (after lower-casing)
→ COMMENT, PREAMBLE, MACRODEF; anything else → REGULAR (L-024, L-022).

### 2.5 Comment bodies

After `@comment` (any case) in AfterType, `{` or `(` starts the comment body,
lexed directly as one STRING token; mode → Top afterwards (V-036, L-028).
- `{...}`: like a braced string (§2.6).
- `(...)`: ends at the first `)` at parenthesis depth 0, whatever the brace
  depth; if braces are open then: error `unbalanced braces: too many {'s`
  (L-030); a `}` at brace depth 0 gives `unbalanced braces: too many }'s`.
  Parentheses nest (V-036 `x (y) z`).
- End of input inside the body: EOF, then `syntax error: at end of input,
  expected one of: start of entry ("{" or "(") or quoted string ({...} or
  "...")` (M-P12-LB).
- **No body** (any other token after the type, as in BibTeX's
  `@comment free text`): no entry is returned and no diagnostic is made;
  everything from the start of that token up to the next `@` is skipped,
  without regard to `%`, quotes or braces (V-037, M-P12-CM, W-012..W-015).
  Diagnostics already made while lexing the token stay (M-P12-RB: `"}" in
  strange place`; M-P12-SQ: an invalid character is skipped and `{x}` is
  the body).
The value is the body without delimiters, post-processed like a field (§4.2).

### 2.6 Strings

Braced string: starts at `{` (depth 1), `{`/`}` change the depth, ends at the
`}` returning to depth 0. `"`, `@`, `%`, `\`, `(`, `)` are ordinary
(V-002, V-013, V-014, V-011: `\{` does not escape).
Quoted string: starts at `"`, depth 0; `{`/`}` change the depth; a `"` at depth
0 ends it (V-002, V-012: `\"` does not escape); a `}` at depth 0 gives error
`unbalanced braces: too many }'s` and lexing continues (M-P3-DQ).
At end of input inside a string, the string is discarded and the token is EOF
(L-033, L-034, V-003). No diagnostic for the unterminated string itself.

**NUL bytes** in a string or comment body become U+FFFD with the warning
`invalid UTF-8 byte sequence (replaced with U+FFFD)` (Z-003..Z-005). The warning is
given at most **once per line**, wherever on the line the NUL bytes are (in strings, comments
or top-level junk, in one entry or several; Z-006..Z-009). Found by the TeX Live sweep
(`doc/latex/umthesis/felty.bib`).

**Whitespace inside strings.** The token text keeps all characters except:
- `\r` is deleted (WS-11, WS2-8).
- The text is divided into *pieces* at `{`, `}`, `"`, `(`, `)` and `\n`
  (each a piece boundary). A piece that starts with `\n` (a *newline piece*)
  extends to the next boundary character **or backslash**; in it `\n`, `\t`,
  VT and FF all become spaces (WS-4..WS-6, WS3-1, WS3-7, `enum_tabs`). A piece
  consisting of exactly one tab becomes a space (`enum_tabs`). After a
  backslash the rest of the piece is ordinary (MS-007).
- Tabs elsewhere are kept (WS-1, WS-3, WS-7).

**Runaway warning.** When a string (or comment body) contains a newline after
which the next line matches `[ \t]*[A-Za-z][A-Za-z0-9:+/'.-]*[ \t]*=`,
Text::BibTeX warns `possible runaway string started at line S` (S = line of
the opening delimiter; diag line = the matching line). At most once per string
(R-001..R-016, T-012..T-016).

### 2.7 Line numbers

Diags carry the lexer's current line when they are made. For syntax errors
this is the line at the *end* of the offending token (N-001); for `undefined
macro` the line of the macro token (N-002); for junk the line of the `@`
(N-003); `at end of input` uses the last line (N-004). Every `\n` is counted
(N-019).

---

## 3. Grammar and error handling

One call of `Text::BibTeX::Entry->new` parses until it can return an
*entry*:

```
entry    : AT NAME body
body     : STRING                       -- comment entries
         | ENTRY_OPEN contents ENTRY_CLOSE
contents : <regular>  (NAME|NUMBER) [ COMMA fields ]
         | <macrodef> fields
         | <preamble> value
fields   : [ field { COMMA [ field ... ] } ]     -- empty allowed; trailing comma allowed
field    : NAME EQUALS value
value    : simple { HASH simple }
simple   : STRING | NUMBER | NAME           -- NAME = macro reference
```

An entry may have a key and no fields: `@misc{k}` (V-038, W-016; BibTeX
accepts it, 0.91 did not). (V-023 trailing comma; V-039 `@misc{k,}`; V-024
`,,`; V-043 the key cannot be a string.)

### 3.1 Iteration

- If the input has no `@` at all, `syntax error: at end of input, expected
  "@"` is reported and no entry is returned (T-001..T-004; biber never parses
  files without `@`).
- An entry is returned for every `@` followed by a NAME, except `@comment`
  without a body (§2.5). An `@` as the last character gives `syntax error: at
  end of input, expected name (...)` (W-030).
- A missing entry type (`@{`, `@,`, `@123`, …): `found "X", expected name
  (...)`, resynchronisation to the next AT (§3.4), and parsing goes on; no
  entry is returned for it (L-020, M-P1-*, N-008, W-011). (0.91 stopped
  reading the file here.)
- Order of diagnostics: those made while parsing an entry, then its
  post-processing (undefined macros, macro overrides), then those made while
  reading the token after its closing delimiter (e.g. the junk warning for the
  next entry; `fuzz`). After a "skipping to next @" error the skip (and its
  junk warning) comes *before* post-processing (`fuzz`).

### 3.2 Syntax error messages

`syntax error: found "X", expected E` (or `syntax error: at end of input,
expected E` when LA is EOF), where X is the token text (NAME/NUMBER text; a
STRING with its delimiters, after §2.6 processing; `{`, `}`, `(`, `)`, `=`,
`#`, `,`, `@`) **cut to at most 200 bytes** at a character boundary and
followed by `...` if longer (W-028; `fuzz`); `%` in it is literal (P-001..
P-007, W-029). E is one description or `one of: A, B or C`, in this order:

| token | description |
|---|---|
| NUMBER | `number` |
| NAME | `name (entry type, key, field, or macro name)` |
| ENTRY_OPEN | `start of entry ("{" or "(")` |
| ENTRY_CLOSE | `end of entry ("}" or ")")` |
| STRING | `quoted string ({...} or "...")` |
| COMMA, EQUALS, AT | `","`, `"="`, `"@"` |

Where the errors arise and how parsing recovers (§3.4):

| Position | Expected set | Recovery |
|---|---|---|
| type | NAME | resync to {AT}; no entry |
| body start, LA an @-name | ENTRY_CLOSE, suffix ` (skipping to next "@")` | restart at the @-name (W-006, L-012) |
| body start, LA a STRING (regular, macrodef) | ENTRY_OPEN | resync to {AT} (N-007) |
| body start, anything else | ENTRY_OPEN, STRING | resync to {AT} (M-P2b-BS, M-P2-SQ) |
| contents start, LA not suitable for the metatype (regular: NAME/NUMBER; macrodef: NAME/ENTRY_CLOSE; preamble: NAME/NUMBER/STRING) | NUMBER, NAME, ENTRY_CLOSE, STRING (whatever the metatype) | resync to {ENTRY_CLOSE} (V-040, M-P3-LB, M-P11-RB) |
| after the key, LA not COMMA/ENTRY_CLOSE | COMMA | resync to {ENTRY_CLOSE} (M-P4-LB, W-017, W-002) |
| fields: not NAME/ENTRY_CLOSE/@-name | NAME, ENTRY_CLOSE | resync to {ENTRY_CLOSE} (W-018) |
| field: after NAME | EQUALS | resync to {COMMA, ENTRY_CLOSE} (P-001, M-P6-LB, W-003) |
| simple value | NUMBER, NAME, STRING | resync to {HASH, COMMA, ENTRY_CLOSE} (L-039) |
| body end (incl. an @-name in field position) | ENTRY_CLOSE, suffix ` (skipping to next "@")` | skip to the next `@` (§3.3) |

Loops do not check what follows them: `title = {x} note = {y}` fails only at
the body end (L-038). Field names starting with a digit are NAMEs (`7m`) and
give `syntax error: invalid field name "7m": cannot start with digit`
(reported before the next token is read; the field is still recorded and
parsing goes on, parse_ok false; M-P10-DG, N-006); a NUMBER in field
position is the generic error (W-018).

### 3.3 Skipping to the next `@`, and @-names

On the body-end error the offending token is dropped and the lexer switches
to Top mode right after it: everything up to the next `@` is junk and is
counted (W-007: `note = {y}} ` counts 5; braces and quotes are not skipped
over, W-009; `%` comments are respected, W-010). An `@` inside the dropped
token is lost with it (W-008: `n@misc`).

An **@-name** (a NAME or NUMBER token starting with `@`, read inside an
entry) is taken for the start of a new entry wherever a key alternative is
not possible: in field-name position it ends the fields (body-end error, as
above), and when it is the offending token of a body-end error, of an error
after the key or after a field name, or is met while resynchronising, the
current entry is abandoned at once (no further errors for it) and parsing
restarts at its `@` (L-001, L-012, M-P5-AT, M-P8-AT, W-002..W-006). An
@-name is accepted as a key (W-001) and as a macro in a value (W-005);
it is an ordinary type after `@` (L-021).

### 3.4 Resynchronisation

To resynchronise to a set S, tokens are consumed until LA ∈ S or EOF (an
@-name abandons the entry, §3.3). There is no state between calls (0.91's
global "consumed" flag is gone: N-020, M-P6-CM).

### 3.5 parse_ok

`parse_ok` is false after any syntax error or `error:` diag (unbalanced
braces); warnings, including invalid tokens, do not affect it (W-023,
M-P7-SQ).

---

## 4. Values, post-processing and macros

### 4.1 Field values

A field value is the concatenation of its simple values: string contents
without delimiters, number text, or a macro's expansion (§4.3). Simple values
that failed to parse contribute nothing (L-036 `title = # {x}` → `x`; L-037).
The value is **undef** (`Entry::get` returns undef) if no simple value was
parsed (L-039, M-P6-EQ) or if the value is exactly one macro that is undefined
or defined without text (V-005, V-032, W-026); `undefd # undefd` and `{} #
undefd` give `""` (L-002). Preamble and comment values are undef in the same
cases (L-026, M-P11-*).

### 4.2 Whitespace post-processing

For regular-entry fields, preamble and comment values: runs of **spaces**
(only U+0020) become one space and leading/trailing spaces are removed, on the
final concatenated string (V-001, V-006, V-007, WS-8, WS-16). Tabs, VT, FF,
NBSP, U+2003 are untouched (WS-1, WS-3, WS-7, WS-9, WS-14, WS-15).
`@string` values are **not** collapsed (V-008, MD-1).

### 4.3 Macro expansion

Macro names are NAMEs, looked up case-insensitively with the lower-casing of
§2.4 (V-008, U-1, W-027). An undefined macro gives `warning: undefined macro
"NAME"` with the name *as written* and expands to nothing. A macro defined
without text (§4.4) expands to nothing, silently.

### 4.4 `@string`

The definitions of one `@string` are made in turn: each value is expanded
with the definitions made so far (warnings as usual), and if the value had at
least one parsed simple value the macro (lower-cased name) is defined with
the expansion — with no text if the expansion is undef (§4.1) — warning
`overriding existing definition of macro "NAME"` if it existed (V-046, V-047,
N-005; biber drops these). A definition whose value failed to parse defines
nothing (MS-006). The values handed back are those expansions:
`@string{m = "a" # m # "b"}` with `m` undefined defines and reports `ab`
(MS-001..MS-005, W-025, W-026). (0.91 expanded the values a second time.)

The table is global: definitions persist across entries, files and
refsections until `delete_all_macros`.

### 4.5 Fields, duplicates, keys, lines

Field names are lower-cased as in §2.4 (V-025, W-027); keys keep their case
(V-025) and may contain any name bytes incl. `@`, non-ASCII, start with
digits (V-042, KEYSTART-*). Duplicate fields are all kept in `fieldlist`
order, and `get` returns the **last** value for every occurrence (V-026).
`line` is the line of the `@`; `line($f)` is the line of the field name of
the last occurrence of `$f` (biber 2.23 relies on these; tested in
`crates/btparse/src/compat.rs`).

### 4.6 Preamble and comment

`@preamble` value: like a field (V-035, N-017). Comment value: §2.5,
collapsed (V-036, L-028).

---

## 5. `split_list`

`split_list(S, D, FILE, LINE, DESC)` (S in NFC, D = biber's
`namesep`/`listsep`, DESC = `name` or `list item`):

- A delimiter occurrence is at byte position i with: brace depth 0; i ≥ 1 and
  `S[i-1]` is a space; `S[i .. i+|D|]` equals D after ASCII-lower-casing the
  **string** side only (D itself is not lower-cased) (split_list:1..4); and
  `S[i+|D|]` exists and is a space. Tabs and `~` do not count
  (split_list:19..23).
- The piece before the delimiter ends at i-1 (excluding the space); the next
  starts at i+|D|+1. Pieces are **not trimmed** (split_list:5 `A  and   B` →
  `"A "`, `"  B"`).
- Empty input → empty list. Brace depth is tracked on `{`/`}`; an unmatched
  `}` gives `unmatched '}' (ignoring)` (depth stays 0); depth > 0 at the end
  gives `unmatched '{' (ignoring)` (split_list:31..33). These warnings carry
  FILE and LINE but no item.
- A piece that is empty (stop ≤ start: `A and and B`, ` and B`, `A and `) is
  **undef**, with the warning `DESC N, warning: empty DESC` (N 1-based)
  (split_list:9, split_list2). (0.91 aborted on some of these.)

## 6. `split_name`

Input: one name, NFC, normally already sanitised by biber (single spaces).
Warnings carry FILE, LINE and `name N` (biber's position of the name).

### 6.1 Tokens

Scan bytes with brace depth: at depth 0, space, tab, `\n`, `\r` and `,` end a
token, `,` additionally records a comma at position = number of tokens so far.
Braces belong to tokens; an unmatched `}` at depth 0 warns `unmatched '}'
(ignoring)` and stays in the token; depth > 0 at the end warns `unmatched '{'
(ignoring)`. Each brace warning is reported **twice** (`namewarn`). `~` and
`-` are not separators (names:76..79). Special characters (`{\...}`) are
ordinary braced text here.

### 6.2 Commas

Let n = number of tokens, c = comma positions.
- More than 2 commas: warning `too many commas in name (removing extras)`.
  Of the first three commas c1, c2, c3: if all three are at the same position
  (no tokens between them) all commas are dropped; else if c1 = c2 or
  c2 = c3, only c1 is kept; else c1 and c2 are kept (`enum_commas`: `A,,,B`
  → first `A`, last `B`; `A,B,,C` → last `A`, first `B C`; `A,B,C,D` → last
  `A`, jr `B`, first `C D`).
- Else if the last comma is at n (trailing): warning `comma(s) at end of name
  (removing)`, all trailing commas are removed (names3:40..47).
- Otherwise consecutive commas are kept as they are: `Doe,, John` and
  `Doe, , John` (c1 = c2) give last `Doe`, first `John` (names:91, names3:48).

### 6.3 Lower-case tokens

A token is *lower-case* iff its first code point is in the btparse lower-case
set: ASCII `a`–`z` plus exactly General_Category=Ll **as of Unicode 16.0**
restricted to NFC-stable characters (`scan_lower`: exhaustive scan of all code
points; 0.91 used Unicode 6.1: names2:62..91). Tokens starting with `{`, `\`,
a digit or punctuation are never lower-case, including special characters
like `{\'e}cole`, `{\relax d}e` (names:29..55). The table is
`crates/btparse/src/lower_table.rs` (from `lower_ranges.txt` by
`gen_lower_table.py`). Locale does not matter.

### 6.4 Parts

- **0 commas** (`First von Last`): if no token is lower-case, last = final
  token, first = the rest. Else von starts at the first lower-case token vs and
  runs while tokens are lower-case (end ve); if ve = n then ve := n-1. first =
  [0,vs), von = [vs,ve), last = [ve,n) (names:14..21, names3:66..76).
- **1 comma** (`von Last, First`) at c1, **2 commas** (`von Last, Jr, First`)
  at c1, c2: if c1 > 0 and token 0 is lower-case, the von run starts at 0 and
  extends while tokens are lower-case **without stopping at the comma**; if it
  ends exactly at c1 it is shortened by one. von = [0,ve), last = [ve,c1)
  (empty if ve ≥ c1), jr = [c1,c2), first = [c1 or c2, n). Hence `a, b` →
  von `a b`, first `b`, last empty (names2:1..21, `enum_commas`).
- With commas, an empty last part gives the warning `name has no last name`
  (after the comma warnings; `, John`, `a, b`, `,,,`; names:22, names:94..95,
  `enum_commas`).

### 6.5 Unbalanced braces

With unbalanced braces combined with commas inside the unclosed group the
results are best effort (`NameAnomaly::UnbalancedBraces`; the fuzz test
excludes them). There are no crashes in 1.00 (names3:45..47, `,Doe`).

## 7. Formatting (`format` with `BTJ_MAYTIE`)

### 7.1 Joining

One part, tokens t0..tk-1: k=1 → t0; k=2 → `t0~t1`; k≥3 → t0, then `~` if
t0 is *short* else a space, then the middle tokens separated by spaces, then
`~` before the last token (names:3..8, names2:22..60). Tokens are copied
verbatim (braces, `~` kept). Empty part → empty string.

### 7.2 Short tokens

A token is short if its length < 3, where length counts the code points of
the token's NFD form (biber passes NFD text) **except combining marks** (any
`\p{M}`, spacing marks too), not braces (names-nfd:1..10: `Éb` = 2, `Ébc` = 3,
`Q̈̈` = 1, `किक` = 2, `李` = 1, but a Hangul syllable counts its jamo: `김` = 3,
`가나` = 4; found by the 2.23 fuzz run); a group `{\...}` at brace depth 0 counts as one character (special
character); other braced text counts its characters (`{\'E}b` = 2, `{\ss}xy` =
3, `{{\'E}}` = 3, `{x\'E}` = 4, `\'Eb` = 4, `{}{}{}` = 0, `李李李` = 3)
(names2:22..60, names3:6..22).

## 8. Diagnostics

### 8.1 Format

Every diag is a `Text::BibTeX::Error` with a severity (`warning`, `error`,
`notify`, `fatal`), a class and a location; `as_string` is
`[FILE, ][line N, ][DESC N, ]CLASS: MESSAGE` with the unknown parts left out
(`f.bib, name 2, warning: ...` without a line). CLASS is `warning`,
`error` or `syntax error` (severity `warning` for the first, `error` for the
others). In parses FILE is the `filename` open option.

### 8.2 Catalogue

Warnings: `N characters of junk seen at toplevel`; `undefined macro "M"`;
`overriding existing definition of macro "M"`; `"C" in strange place --
should get a syntax error`; `entry started with "O", but ends with "C"`;
`start of string seen at weird place`; `possible runaway string started at
line S`; `invalid token (text was 'C')`; `invalid token (character \xNN)`;
`invalid UTF-8 byte sequence (replaced with U+FFFD)`. Errors: `unbalanced
braces: too many }'s`; `unbalanced braces: too many {'s`; `comment entries
must be delimited by either braces or parentheses`. Syntax errors: §3.2.
Name/list warnings: §5, §6.

## 9. biber's round trip (crate `compat`)

Pass 1 writes, with `$curline` = 1 and `$at_line(L)` = "if L is after
`$curline`, add newlines up to line L, else (if the text so far does not end
in a newline) a space", per entry: `$at_line(line)`; regular `@TYPE{KEY,`,
then per `fieldlist` occurrence `$at_line(line(F))` and `  F = {V},` (V =
decoded `get(F)`, undef → empty), then `}`; preamble `@PREAMBLE{"V"}`;
comment `@COMMENT{V}`; macrodef `@STRING{` + `N = {V}` for the first
definition and `$at_line(line(N))` + `,N = {V}` for the others, then `}`;
finally a newline. Pass 2 parses that text with the same global state, so
entries and fields keep their lines. Decoded values with unbalanced braces
change pass 2; `compat::braces_round_trip` detects them.

## 10. Known gaps

- Names with unbalanced braces combined with commas are best effort (§6.5).
- Invalid UTF-8 other than NUL cannot occur in biber's input (it is
  decoded); the crate takes `&str`.

## 11. Differential testing

`gen.pl SEED N` generates random requests (mostly-valid `.bib` text with
character mutations, multi-file sequences, names, name lists); `vectors.pl`
runs them through Text::BibTeX exactly as biber 2.23 does (error objects
collected through `$Text::BibTeX::Error::Handler`, names and lists located
in `test.bib` line 1); `cargo test -p btparse --test fuzz_vectors` compares.

Results (2026-11-30, Text::BibTeX 1.00): 40,000 random requests (seed 7:
17,171 single files, 5,688 multi-file sequences, 11,287 names, 5,854 name
lists): **0 mismatches** (23 names with unbalanced braces excluded, §6.5).
Committed sets: 795 spec vectors (`tests/data/spec_cases.jsonl`), 6,000
random vectors (seed 11, `tests/data/fuzz_vectors.jsonl`).
