<!-- Draft upstream issue for plk/biber. Posted as https://github.com/plk/biber/issues/574 (2026-11-30). Tracks BB-220 (docs/biber-bugs.md). -->

**Title:** The "uses the sorting template '…', which is not defined" warning is only given for the first data list (autovivification)

---

🤖 This issue was identified by Claude Opus 5.5, and the text below is entirely written by Claude Opus 5.5

Checked with biber 2.23 (tag v2.23, ac51dcf; `dev` has nothing newer).

This is a small slip in the warning I suggested in #559 (item 4). When two data lists name the same undefined sorting template, only the first gets the warning. A `.bcf` with two such lists can be made from

```latex
\documentclass{article}
\begin{filecontents*}[overwrite]{\jobname.bib}
@book{a, author = {Smith, John}, title = {Title}}
\end{filecontents*}
\usepackage[defernumbers]{biblatex}
\addbibresource{\jobname.bib}
\begin{document}
\cite{a}
\newrefcontext[sorting=nyt]
\printbibliography
\newrefcontext[sorting=nyt, labelprefix=P]
\printbibliography
\end{document}
```

by changing `sortingtemplatename="nyt"` to `sortingtemplatename="nosuch"` in its two `<bcf:datalist>` elements. `biber` then warns once:

```
WARN - Datalist 'nyt/global//global/global/global' uses the sorting template 'nosuch', which is not defined - using the global sorting template instead
```

and `biber --sortlocale=en_US` warns for both lists (the second one is `nyt/global/44C29EDB103A2872F519AD0C9A0FDAAA/global/global/global`).

After the check, `parse_ctrlfile` looks up the template's locale with `getblxoption(undef, 'sortingtemplate')->{$name}->{locale}`, which autovivifies `{$name}` as `{}`, so the next list's check finds the template defined. With `--sortlocale` that lookup is short-circuited. (Sorting itself isn't affected: `generate_sortdataschema` already treats an empty template as undefined.)

### Suggested fix

```diff
--- a/lib/Biber.pm
+++ b/lib/Biber.pm
@@ -1092,7 +1092,7 @@ SECTION: foreach my $section ($bcfxml->{section}->@*) {
     # Potentially, the locale could be different for the first field in the sort spec in which
     # case that might give wrong results but this is highly unlikely as it is only used to
     # determine sortinithash in DataList.pm and that only changes \bibinitsep in biblatex.
-    $datalist->set_sortinit_collator(Biber::UCollate->new_sortinit(Biber::Config->getoption('sortlocale') || Biber::Config->getblxoption(undef, 'sortingtemplate')->{$datalist->get_sortingtemplatename}->{locale}));
+    $datalist->set_sortinit_collator(Biber::UCollate->new_sortinit(Biber::Config->getoption('sortlocale') || (Biber::Config->getblxoption(undef, 'sortingtemplate')->{$datalist->get_sortingtemplatename} // {})->{locale}));
 
     if ($logger->is_debug()) {# performance tune
       $logger->debug("Adding datalist of type '$ltype' with sortingtemplate '$lstn', sortingnamekeytemplatename '$lsnksn', labelprefix '$lpn', uniquenametemplate '$luntn', labelalphanametemplate '$llantn' and name '$lname' for section $lsection");
```

With this change both lists get the warning with and without `--sortlocale`, and the `.bbl` is unchanged. All tests in `t/` pass on v2.23 with this patch, together with the patches of the other issues I'm filing alongside it, including the end-to-end tests run with `BIBER_DEV_TESTS=1`.
