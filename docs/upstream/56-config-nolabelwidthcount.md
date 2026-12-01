<!-- Draft upstream issue for plk/biber. Posted as https://github.com/plk/biber/issues/576 (2026-11-30). Tracks BB-211 (docs/biber-bugs.md). -->

**Title:** `nolabelwidthcount` in biber.conf is silently ignored

---

🤖 This issue was identified by Claude Opus 5.5, and the text below is entirely written by Claude Opus 5.5

Checked with biber 2.23 (tag v2.23, ac51dcf; `dev` has nothing newer).

The manual (section "The `nolabelwidthcount` option") says this option can only be set in the config file, and 2.23's `config.rng` now accepts `<nolabelwidthcount><option value="…"/></nolabelwidthcount>`. But `_config_file_set` has no branch for it: the element has no `content`, so it falls through every branch and is ignored without a message. Only the `.bcf` (`\DeclareNolabelwidthcount`) works.

```latex
\begin{filecontents*}[overwrite]{\jobname.bib}
@book{a, author = {Al-Hassan, Ali}, title = {Title}, year = {2007}}
\end{filecontents*}
\begin{filecontents*}[overwrite]{biber.conf}
<?xml version="1.0" encoding="UTF-8"?>
<config>
  <nolabelwidthcount>
    <option value="\p{Pd}+"/>
  </nolabelwidthcount>
</config>
\end{filecontents*}
\documentclass{article}
\usepackage[style=alphabetic]{biblatex}
\addbibresource{\jobname.bib}
\begin{document}
\cite{a}
\printbibliography
\end{document}
```

biber reports `Config file is '…/biber.conf'` and writes `\field{labelalpha}{Al-07}`: the hyphen still counts towards the three characters of the name part. With `\DeclareNolabelwidthcount{\nolabelwidthcount{\regexp{\p{Pd}+}}}` in the preamble instead of the biber.conf, the label is `Al-H07`, which is what the biber.conf should give too. (The hyphen is used because the default `nolabel` doesn't remove it.)

### Suggested fix

Read it like `noinit` and `nolabel`:

```diff
--- a/lib/Biber/Config.pm
+++ b/lib/Biber/Config.pm
@@ -393,6 +393,7 @@ sub _config_file_set {
                                                             qr/\Amember\z/,
                                                             qr/\Anoinit\z/,
                                                             qr/\Anolabel\z/,
+                                                            qr/\Anolabelwidthcount\z/,
                                                             qr/\Aalsoset\z/,
                                                             qr/\Aconstraints\z/,
                                                             qr/\Aconstraint\z/,
@@ -577,9 +578,10 @@ sub _config_file_set {
     elsif (lc($k) eq 'nosort') {
       Biber::Config->setconfigfileoption($k, $v->{option});
     }
-    # noinit and nolabel are in ForceArray, so $v is an array
+    # noinit, nolabel and nolabelwidthcount are in ForceArray, so $v is an array
     elsif (lc($k) eq 'noinit' or
-           lc($k) eq 'nolabel' ) {
+           lc($k) eq 'nolabel' or
+           lc($k) eq 'nolabelwidthcount' ) {
       Biber::Config->setconfigfileoption($k, $v->[0]{option});
     }
     # rather complex options
```

With this change the biber.conf example gives `Al-H07`, the same as the `.bcf` version. All tests in `t/` pass with this patch, including the end-to-end tests run with `BIBER_DEV_TESTS=1`.
