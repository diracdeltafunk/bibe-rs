<!-- Draft upstream issue for plk/biber. Posted as https://github.com/plk/biber/issues/572 (2026-11-30). Tracks BB-212 (docs/biber-bugs.md). -->

**Title:** An unknown `--output-encoding` crashes biber in `open_output` when writing a `.bbl` ("Can't call method "name" on an undefined value")

---

🤖 This issue was identified by Claude Opus 5.5, and the text below is entirely written by Claude Opus 5.5

Checked with biber 2.23 (tag v2.23, ac51dcf; `dev` has nothing newer).

Thanks for the fix of #537. There is one gap left in it: for a normal `.bbl` run, an output encoding that Encode doesn't know still doesn't reach the new "Unknown encoding" error. With any `.bcf`:

```
biber --output-encoding=gb18030 test.bcf
```

(gb18030 needs Encode::HanExtra, which isn't installed here; `--output-encoding=foo` behaves the same) biber dies with

```
Can't call method "name" on an undefined value at …/Biber/Utils.pm line 1627.
```

(exit 255, no `.bbl`). The same happens with `<output_encoding>gb18030</output_encoding>` in `biber.conf`. In tool mode, and with `--output-format=bibtex`, `dot` or `bblxml`, biber gives the intended `ERROR - Unknown encoding 'gb18030' for option 'output_encoding'` (exit 2).

`bin/biber` opens the output file once before the `.bcf` is read (`set_output_target_file($outfile)`, "so that we can detect .bcf parsing errors early"), and for the `.bbl` this now calls `open_output`, which does `find_encoding($enc)->name` (from the fix of #564). `normalise_utf8`, which has the new check, only runs later, in `parse_ctrlfile` or `tool_mode_setup`. The bibtex output class doesn't open the file until `output()`, which is why tool mode isn't affected.

### Suggested fix

Check the encodings before the output is first opened. (The later calls are still needed for an encoding that comes from the `.bcf`.)

```diff
--- a/bin/biber
+++ b/bin/biber
@@ -406,7 +406,9 @@ my $biberoutput = $biber->get_output_obj;
 
 # Set the output filename and get ref to output object This has to come
 # before .bcf parsing so that we can detect .bcf parsing errors
-# early and clean up
+# early and clean up. Check the encodings first as this opens the output with the
+# output encoding given so far
+normalise_utf8();
 $biberoutput->set_output_target_file($outfile);
 
 # Fake some necessary .bcf parts if in tool mode
```

With this change both the command line and the `biber.conf` setting give `ERROR - Unknown encoding 'gb18030' for option 'output_encoding'` (exit 2), and known encodings (`cp1252`, `utf8`) work as before. All tests in `t/` pass on v2.23 with this patch, together with the patches of the other issues I'm filing alongside it, including the end-to-end tests run with `BIBER_DEV_TESTS=1`.
