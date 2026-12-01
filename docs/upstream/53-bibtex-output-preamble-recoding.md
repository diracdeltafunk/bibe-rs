<!-- Draft upstream issue for plk/biber. Posted as https://github.com/plk/biber/issues/573 (2026-11-30). Tracks BB-230 (docs/biber-bugs.md). -->

**Title:** Tool/bibtex output: `@preamble` is not converted by `--output-safechars`, nor recoded when the output encoding can't represent it

---

🤖 This issue was identified by Claude Opus 5.5, and the text below is entirely written by Claude Opus 5.5

Checked with biber 2.23 (tag v2.23, ac51dcf; `dev` has nothing newer).

The new `@preamble` output in bibtex output (`create_output_misc` in `Output/bibtex.pm`) writes the preambles as they are, while the entries are converted to macros. With `x.bib`:

```bibtex
@preamble{"\newcommand{\caf}{café}"}
@book{a, title={Café}}
```

`biber --tool --output-safechars x.bib` writes

```bibtex
@PREAMBLE{{\newcommand{\caf}{café}}}

@BOOK{a,
  TITLE = {Caf\'{e}},
}
```

and `biber --tool --output-encoding=cp1251 x.bib` writes the preamble as `{\newcommand{\caf}{caf\x{00e9}}}`, which isn't valid LaTeX, with the Perl warning `"\x{00e9}" does not map to cp1251 at …/Biber/Utils.pm line 1605.` (the title is `Caf\'{e}`, with biber's usual warning that the entry was recoded). The `.bbl` writer already handles both cases for `\preamble`: with the same data, `--output-safechars` and `--output-encoding=cp1251` both give `\newcommand{\caf}{caf\'{e}}` in the `.bbl`.

### Suggested fix

Do the same as `Output/bbl.pm` does for `\preamble`:

```diff
--- a/lib/Biber/Output/bibtex.pm
+++ b/lib/Biber/Output/bibtex.pm
@@ -492,8 +492,16 @@ sub create_output_misc {
   my $pa = $Biber::MASTER->get_preamble or return;
   my $fc = Biber::Config->getoption('output_fieldcase');
   my $name = $fc eq 'upper' ? 'PREAMBLE' : $fc eq 'title' ? 'Preamble' : 'preamble';
+  my $outenc = Biber::Config->getoption('output_encoding');
   foreach my $p ($pa->@*) {
-    $self->{output_data}{HEAD} .= "\@${name}{{$p}}\n\n";
+    my $out = $p;
+    # As for the entries (and the .bbl's \preamble), convert UTF-8 to macros if
+    # requested or if the output encoding can't represent the preamble
+    if (Biber::Config->getoption('output_safechars') or
+        not eval { encode($outenc, NFC($p), Encode::FB_CROAK | Encode::LEAVE_SRC); 1 }) {
+      $out = latex_recode_output($p);
+    }
+    $self->{output_data}{HEAD} .= "\@${name}{{$out}}\n\n";
   }
   return;
 }
```

(`$out` rather than assigning to `$p`, which aliases the preamble data.) With this change both commands write `@PREAMBLE{{\newcommand{\caf}{caf\'{e}}}}`, and with `--output-encoding=latin1`, which can represent `é`, the preamble is written unchanged as before. All tests in `t/` pass on v2.23 with this patch, together with the patches of the other issues I'm filing alongside it, including the end-to-end tests run with `BIBER_DEV_TESTS=1`.
