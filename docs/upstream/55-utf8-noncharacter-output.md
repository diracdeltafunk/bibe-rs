<!-- Draft upstream issue for plk/biber. Posted as https://github.com/plk/biber/issues/575 (2026-11-30). Tracks BB-200 (docs/biber-bugs.md). -->

**Title:** Unicode noncharacters (U+FDD0, U+FFFE, …) are written to the `.bbl` as the text `\x{FDD0}`

---

🤖 This issue was identified by Claude Opus 5.5, and the text below is entirely written by Claude Opus 5.5

Checked with biber 2.23 (tag v2.23, ac51dcf; `dev` has nothing newer), Perl 5.42.0, Encode 3.21.

Unicode noncharacters (U+FDD0–U+FDEF and U+xFFFE/U+xFFFF in every plane) in the data end up in the `.bbl` as the Perl escape `\x{FDD0}`, which LaTeX then reads as the undefined control sequence `\x`. This is new in 2.23.

```latex
\begin{filecontents*}[overwrite]{\jobname.bib}
@misc{a, title = {x\char"FDD0 y}}
@misc{b, title = {x ﷑ y}}
\end{filecontents*}
\documentclass{article}
\usepackage[backend=biber]{biblatex}
\addbibresource{\jobname.bib}
\begin{document}
\nocite{*}
\printbibliography
\end{document}
```

(The title of `b` contains the character U+FDD1 typed directly, UTF-8 bytes `EF B7 91`.) biber exits normally and writes

```
      \field{title}{x \x{FDD1} y}
      \field{title}{x\x{FDD0} y}
```

and prints `"\x{fdd1}" does not map to UTF-8 at …/Biber/Output/bbl.pm line 811.` (and the same for U+FDD0). pdflatex then stops with `! Undefined control sequence.` at `x \x {FDD1} y`.

The data is read correctly: the `.bcf` gives the data encoding as `utf8`, whose Encode decoder (the lax one) accepts noncharacters, and since #531 `\char"FDD0` is decoded to U+FDD0. But `open_output()` writes UTF-8 output through an `:encoding(UTF-8)` layer (as 2.22 did), and Encode's strict `UTF-8` encoder refuses noncharacters, so the layer falls back to its `PERLQQ` form. (biber 2.22 stopped with a read error for `b` and wrote U+FFFD for `a`.)

I think biber should write these characters unchanged. Since Unicode Corrigendum #9 (2013), noncharacters are allowed in interchange and processes shouldn't reject or replace them just because they are noncharacters. Writing the character the user's data contains is also what biber does for every other character, and it is the only result that a TeX engine can do something with: LuaLaTeX and XeLaTeX treat it like any other character (and use it if the font has a glyph), and pdflatex gives its usual `Unicode character ﷑ (U+FDD1) not set up for use with LaTeX`, which `\DeclareUnicodeCharacter` can fix. Replacing them with U+FFFD would lose the data silently.

### Suggested fix

```diff
--- a/lib/Biber/Utils.pm
+++ b/lib/Biber/Utils.pm
@@ -1625,7 +1625,9 @@ sub open_output {
   my $encode;
   if ($enc) {
     if (lc(find_encoding($enc)->name) =~ m/\Autf-?8/) {
-      $layer = ":encoding($enc)";
+      # Not :encoding(UTF-8): Encode's strict UTF-8 encoder refuses noncharacters
+      # (U+FDD0-U+FDEF, U+xFFFE, U+xFFFF), which the layer then writes as the text \x{FDD0}
+      $layer = ':utf8';
     }
     else {
       $layer = ':raw';
```

Noncharacters are the only characters the strict encoder catches here: surrogates and values above U+10FFFF don't reach the output, as `_tex_char()` leaves them as `\char`, and in a data file they are already replaced by U+FFFD on input (the `.bbl` for such a file is the same with and without the patch). With this change the `.bbl` has `x ﷑ y` and `x﷐ y` (as UTF-8), and LuaLaTeX and XeLaTeX compile the example (with only a "Missing character" warning for Latin Modern). All tests in `t/` pass with this patch, including the end-to-end tests run with `BIBER_DEV_TESTS=1`.
