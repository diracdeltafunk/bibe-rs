<!-- Draft upstream issue for plk/biber. Posted as https://github.com/plk/biber/issues/586 (2026-12-05). Tracks BB-202 (docs/biber-bugs.md). -->

**Title:** Citing an `ids` alias of an entry that is skipped (bad name) crashes biber in `get_dependents`

---

🤖 This issue was identified by Claude Opus 5.5, and the text below is entirely written by Claude Opus 5.5

Checked with biber 2.24 (tag v2.24; `dev` has nothing newer). This is a sibling of #571: that fix covers dependents (`related`, `crossref`, …) which were found but not created, but not a cited alias whose entry isn't created.

```latex
\documentclass{article}
\begin{filecontents}[overwrite]{\jobname.bib}
@book{a, ids = {alias}, author = {,}, title = {Title}}
\end{filecontents}
\usepackage[backend=biber]{biblatex}
\addbibresource{\jobname.bib}
\begin{document}
\cite{alias}
\printbibliography
\end{document}
```

`a` is skipped because of its name (`Name "," in key 'a' has no family part: skipping entry 'a'`), and biber then stops with

```
Can't call method "get_field" on an undefined value at …/Biber.pm line 4776.
```

(exit 60, no `.bbl`). Citing `a` itself instead of `alias` works: biber warns and leaves `a` out.

In `extract_entries`, the alias branch handles a failed `create_entry` with `$section->del_citekey($wanted_key)`, but the alias is already set at that point and `has_citekey` looks through aliases, so `del_citekey('alias')` tests the citekey `a`, which isn't there, and returns without deleting anything. The branch then adds `a` to the citekeys anyway (`has_cited_citekey('alias')` is true). So `alias` stays cited with no entry behind it, and `get_dependents` dies on it.

### Suggested fix

Delete the alias before the citekey, and add the real key only when its entry was created:

```diff
--- a/lib/Biber/Input/file/bibtex.pm
+++ b/lib/Biber/Input/file/bibtex.pm
@@ -279,12 +279,15 @@ sub extract_entries {
         unless ($section->bibentries->entry_exists($rk)) {
           if (my $entry = $cache->{data}{GLOBALDS}{$rk}) {# Look in cache of all datasource keys
             unless (create_entry($rk, $entry, $filename, $smaps, \@rkeys)) {
-              # if create entry returns false, remove the key from the cache
+              # if create entry returns false, remove the key from the cache and
+              # the alias (first, as has_citekey() looks through aliases) and the
+              # citekey from the section
+              $section->del_citekey_alias($wanted_key);
               $section->del_citekey($wanted_key);
               $cache->{orig_key_order}{$filename}->@* = grep {$rk ne $_} $cache->{orig_key_order}{$filename}->@*;
-            biber_warn("Entry with key '$rk' in section '$secnum' is cited and found but not created");
+              biber_warn("Entry with key '$rk' in section '$secnum' is cited and found but not created");
             }
-            if ($section->has_cited_citekey($wanted_key)) {
+            elsif ($section->has_cited_citekey($wanted_key)) {
               $section->add_citekeys($rk);
             }
           }
```

With this change the example runs to the end (exit 0) with the same warnings as when `a` is cited directly (`Name "," in key 'a' has no family part: skipping entry 'a'`, `Entry with key 'a' in section '0' is cited and found but not created`), and LaTeX reports the citation `alias` as undefined. All tests in `t/` pass on v2.24 with this patch (1343/1343), including the end-to-end tests run with `BIBER_DEV_TESTS=1`.
