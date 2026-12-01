<!-- Draft upstream issue for plk/biber. Posted as https://github.com/plk/biber/issues/577 (2026-11-30). Tracks BB-094 (docs/biber-bugs.md). -->

**Title:** labelalpha `varwidth`/`varwidthlist`: the width cache is keyed by field name only, so a second refcontext with another `labelalphanametemplatename` gets wrong labels

---

🤖 This issue was identified by Claude Opus 5.5, and the text below is entirely written by Claude Opus 5.5

Checked with biber 2.23 (tag v2.23, ac51dcf; `dev` has nothing newer).

```latex
\begin{filecontents*}[overwrite]{\jobname.bib}
@book{a, author = {Smith, John}, title = {A}, year = {2000}}
@book{b, author = {Smyth, Jane}, title = {B}, year = {2001}}
@book{c, author = {Jones, Jack}, title = {C}, year = {2002}}
\end{filecontents*}
\documentclass{article}
\usepackage[style=alphabetic]{biblatex}
\DeclareLabelalphaTemplate{
  \labelelement{\field[varwidth]{labelname}}
  \labelelement{\field[strwidth=2,strside=right]{year}}
}
\DeclareLabelalphaNameTemplate[given]{
  \namepart{given}
}
\addbibresource{\jobname.bib}
\begin{document}
\nocite{*}
\printbibliography[title={By family name}]
\begin{refcontext}[labelalphanametemplatename=given]
\printbibliography[title={By given name}]
\end{refcontext}
\end{document}
```

The first list is right: `J02`, `Smi00`, `Smy01`. In the second list (`anyt/global//global/given/global`) the name part is empty: `00`, `01`, `02`. It should be `Jo00`, `Jan01`, `Jac02` (John, Jane, Jack).

With `\field[varwidthlist]{labelname}` the second list gets the labels of the first one (`J02`, `S01`, `Sm00`) instead of `J02`, `Ja01`, `Jo00`.

`_process_label_attributes` keeps the `v` and `l` disambiguation caches in the section, keyed by the field name only (`get_labelcache_v($field)`, `get_labelcache_l($field)`). The first data list fills the `author` cache with family names; the second list then looks up given names in it, finding nothing for `v` and the first list's strings for `l`. The cache contents also depend on the name parts, on the list (`get_visible_alpha`) and on the width options of the label part (`substring_width_max`, the `f` of `varwidthnorm`, `substring_fixed_threshold`), so two label parts on the same field with different options share a cache too: with the same `.bib` and

```latex
\DeclareLabelalphaTemplate{
  \labelelement{\field[varwidth,strwidthmax=1]{labelname}}
  \labelelement{\literal{-}}
  \labelelement{\field[varwidth]{labelname}}
}
```

Smith and Smyth both get `S-S` instead of `S-Smi` and `S-Smy`.

### Suggested fix

Key the caches by everything they depend on:

```diff
--- a/lib/Biber/Internals.pm
+++ b/lib/Biber/Internals.pm
@@ -690,6 +690,10 @@ sub _process_label_attributes {
   my $section = $self->sections->get_section($secnum);
   my @citekeys = $section->get_citekeys;
   my $nindex = first_index {$_ eq $citekey} @citekeys;
+  # The "v" and "l" caches depend on the data list (its name template and visible names),
+  # the name parts and the width options of the label part, not only on the field
+  my $lcachekey = join("\x{10FFFD}", $field // '', $dlist->get_name, ($nameparts // [])->@*,
+                       map {$labelattrs->{$_} // ''} qw(substring_width substring_width_max substring_fixed_threshold));
 
   foreach my $fieldinfo ($fieldstrings->@*) {
     my $field_string = $fieldinfo->[0];
@@ -699,7 +703,7 @@ sub _process_label_attributes {
       # dynamically disambiguated width (individual name disambiguation)
       if ($labelattrs->{substring_width} =~ /v/ and $field) {
         # Use the cache if there is one
-        if (my $lcache = $section->get_labelcache_v($field)) {
+        if (my $lcache = $section->get_labelcache_v($lcachekey)) {
           if ($logger->is_debug()) { # performance tune
             $logger->debug("Using label disambiguation cache (name) for '$field' in section $secnum");
           }
@@ -776,13 +780,13 @@ sub _process_label_attributes {
                            ($nameparts ? '(' . join(',', $nameparts->@*) . ') ' : '') .
                            "in section $secnum:\n " . Data::Dump::pp($lcache));
           }
-          $section->set_labelcache_v($field, $lcache);
+          $section->set_labelcache_v($lcachekey, $lcache);
         }
       }
       # dynamically disambiguated width (list disambiguation)
       elsif ($labelattrs->{substring_width} =~ /l/ and $field) {
         # Use the cache if there is one
-        if (my $lcache = $section->get_labelcache_l($field)) {
+        if (my $lcache = $section->get_labelcache_l($lcachekey)) {
           if ($logger->is_debug()) { # performance tune
             $logger->debug("Using label disambiguation cache (list) for '$field' in section $secnum");
           }
@@ -804,7 +808,7 @@ sub _process_label_attributes {
                            ($nameparts ? '(' . join(',', $nameparts->@*) . ') ' : '') .
                            "in section $secnum:\n " . Data::Dump::pp($lcache));
           }
-          $section->set_labelcache_l($field, $lcache);
+          $section->set_labelcache_l($lcachekey, $lcache);
         }
       }
       # static substring width
```

With this change the second list gets `Jo00`, `Jan01`, `Jac02` (and `J02`, `Ja01`, `Jo00` with `varwidthlist`), the first list is unchanged, and the second template gives `S-Smi` and `S-Smy`. All tests in `t/` pass with this patch, including the end-to-end tests run with `BIBER_DEV_TESTS=1`.
