<!-- Draft upstream issue for plk/biber. Posted as https://github.com/plk/biber/issues/571 (2026-11-30). Tracks BB-201 (docs/biber-bugs.md). -->

**Title:** A `related`/`crossref`/`xref`/`xdata` key pointing to an entry that is skipped (bad name, or `entrynull`) crashes biber in `get_dependents`

---

🤖 This issue was identified by Claude Opus 5.5, and the text below is entirely written by Claude Opus 5.5

Checked with biber 2.23 (tag v2.23, ac51dcf; `dev` has nothing newer).

```latex
\documentclass{article}
\begin{filecontents*}[overwrite]{\jobname.bib}
@book{a, author = {Smith, John}, title = {Title}, related = {b}}
@book{b, author = {Jones, Ann}, translator = {,}, title = {Other}}
\end{filecontents*}
\usepackage{biblatex}
\addbibresource{\jobname.bib}
\begin{document}
\cite{a}
\printbibliography
\end{document}
```

biber skips `b` because of its name (`Name "," in key 'b' has no family part: skipping entry 'b'`), but then dies:

```
Can't call method "get_field" on an undefined value at …/Biber.pm line 4758.
```

(exit 60, empty `.bbl`). `crossref = {b}`, `xref = {b}` and an `@xdata{b, translator = {,}}` used through `xdata = {b}` crash the same way, as does a sourcemap that drops the dependent entry:

```latex
\DeclareSourcemap{\maps[datatype=bibtex]{\map{
  \step[fieldsource=note, match=drop, final]
  \step[entrynull]}}}
```

with `@book{a, …, related = {b}}` and `@book{b, …, note = {drop}}`. (biber 2.22 crashes the same way on the sourcemap example, at line 4756; the bad-name example only crashes since 2.23, which now skips such entries.) This is a different path to the crash of #536: there the dropped entry was already in the section's citekeys; here it is a dependent.

When `extract_entries` is asked for the dependent `b`, it finds it in the data, so it doesn't return it as missing, but `create_entry` returns false and no entry is created. `get_dependents` then recurses with `b` and calls `get_field` on the missing entry. I think a dependent that was found but not created should be treated like one that wasn't found: biber then removes the reference with its usual warning and writes the citing entry.

### Suggested fix

```diff
--- a/lib/Biber.pm
+++ b/lib/Biber.pm
@@ -4855,6 +4855,11 @@ sub get_dependents {
         }
         $missing->@* = "${package}::extract_entries"->(locate_data_file($name), $encoding, $missing);
       }
+      # Keys which were found but not created (skipped because of bad data or
+      # by a sourcemap) are missing too
+      foreach my $dk ($new_deps->@*) {
+        push $missing->@*, $dk unless $section->bibentry($dk) or first {$dk eq $_} $missing->@*;
+      }
     }
 
     if ($logger->is_debug()) {# performance tune
```

(In `allkeys` sections, entries that aren't created are never in the citekeys, so the existing `has_citekey` test already counts them as missing.) With this change all the examples above write `a` to the `.bbl` (without the link to `b`) and warn, for example `I didn't find a database entry for related entry 'b' in entry 'a' - ignoring (section 0)`. All tests in `t/` pass on v2.23 with this patch, together with the patches of the other issues I'm filing alongside it, including the end-to-end tests run with `BIBER_DEV_TESTS=1`.
