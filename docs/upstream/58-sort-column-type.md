<!-- Draft upstream issue for plk/biber. Posted as https://github.com/plk/biber/issues/578 (2026-11-30). Tracks BB-042 (docs/biber-bugs.md). -->

**Title:** Sorting: `labelyear`/`labelmonth`/`labelday` sort as strings, and a numeric first sort item makes its fallbacks numeric (still in 2.23, from #551)

---

🤖 This issue was identified by Claude Opus 5.5, and the text below is entirely written by Claude Opus 5.5

Checked with biber 2.23 (tag v2.23, ac51dcf; `dev` has nothing newer).

These are items 1 and 2 of #551. Items 3 and 4 of that issue were fixed in 2.23 and it was closed, but these two are unchanged, so here they are again on their own.

```latex
\begin{filecontents*}[overwrite]{\jobname.bib}
@book{y1, title = {T}, date = {0999}}
@book{y2, title = {T}, date = {1000}}
@book{y3, title = {T}, date = {-0050}}
@book{y4, title = {T}, date = {2000}}
@book{y5, title = {T}, date = {0080}}
@book{n1, title = {Zeta}}
@book{n2, title = {Alpha}}
@book{n3, title = {Mu}}
\end{filecontents*}
\documentclass{article}
\usepackage[style=authoryear]{biblatex}
\DeclareSortingTemplate{yr}{\sort{\field{year}}}
\DeclareSortingTemplate{ly}{\sort{\field{labelyear}}}
\DeclareSortingTemplate{yt}{\sort{\field{year}\field{title}}}
\addbibresource{\jobname.bib}
\begin{document}
\nocite{*}
\newrefcontext[sorting=yr]
\printbibliography[title={year}]
\newrefcontext[sorting=ly]
\printbibliography[title={labelyear}]
\newrefcontext[sorting=yt]
\printbibliography[title={year, then title}]
\end{document}
```

biber 2.23 sorts the three lists as

```
yr: y3 y5 y1 y2 y4 n1 n2 n3
ly: n1 n2 n3 y3 y2 y4 y5 y1
yt: y3 y5 y1 y2 y4 n1 n2 n3
```

**1. `labelyear`, `labelmonth` and `labelday` sort as strings.** `sortdataschema` in `DataModel.pm` types only data-model integer and datepart fields (and `citeorder` etc.) as `int`, and the label date fields aren't data-model fields. So `ly` gives −50, 1000, 2000, 80, 999, with the undated entries first, where `yr` gives −50, 80, 999, 1000, 2000 with the undated entries last. `ly` should sort like `yr`.

**2. A sort column's type is taken from its first item only.** `generate_sortdataschema` in `Biber.pm` takes the type of the column from the first `\field` (`[keys $sort->[1]->%*]->[0]`), but the other items are fallbacks for entries which don't have the first. In `yt` the column is numeric because of `year`, so for the undated entries the title is turned into the "not a number" value 2000000000 and they all tie: they come out in input order, `n1 n2 n3` (Zeta, Alpha, Mu), instead of `n2 n3 n1`.

### Suggested fix

Type the label date fields as integers. For item 2, a column whose first item is numeric but which has other items that aren't numeric fields or numeric literals gets a second, string, key after the numeric one: the numeric key orders the numbers as now, and the string key orders the values which aren't numbers among themselves. Simply typing such a column as a string (as I suggested in #551) would sort `yt` with the years as text again (1000 before 80). The standard biblatex templates are not affected: their numeric columns have only numeric fields and numeric literals as fallbacks (`\field{volume}\literal{0}`, `\field{sortyear}\field{year}\literal{9999}`).

```diff
--- a/lib/Biber.pm
+++ b/lib/Biber.pm
@@ -3337,7 +3337,6 @@ sub generate_sortdataschema {
   $list->set_sortingtemplate($schema); # link the sort schema into the list
 
   foreach my $sort ($schema->{spec}->@*) {
-    # Assume here that every item in a sorting spec section is the same datatype
     # See header for data structure
     my $direction = '';
     while (my ($sopt, $val) = each $sort->[0]->%*) {
@@ -3347,9 +3346,18 @@ sub generate_sortdataschema {
         }
       }
     }
-    my $spec = $dm->{sortdataschema}->([keys $sort->[1]->%*]->[0]);
+    # The items are fallbacks for each other, so they need not all have the type of the
+    # first one. A numeric column with other items which are not numeric fields or numeric
+    # literals gets a second, string, key which sorts the values which are not numbers.
+    my @items = $sort->@[1..$sort->$#*];
+    my $spec = $dm->{sortdataschema}->([keys $items[0]->%*]->[0]);
+    my $mixed = ($spec eq 'int' and
+                 grep {my ($name, $attrs) = $_->%*;
+                       $attrs->{literal} ? not looks_like_number($name)
+                                         : $dm->{sortdataschema}->($name) ne 'int'} @items[1..$#items]);
     push $ds->@*, {spec  => "$direction$spec",
-                   $spec => 1}; # Speed shortcut for sortkey extraction sub
+                   $spec => 1, # Speed shortcut for sortkey extraction sub
+                   ($mixed ? (strspec => "${direction}str") : ())};
 
   }
   $list->set_sortdataschema($ds);
@@ -4340,7 +4348,7 @@ sub sort_list {
   my %localecollators;
 
   # Instantiate Sort::Key sorter with correct data schema
-  my $sorter = multikeysorter(map {$_->{spec}} $lsds->@*);
+  my $sorter = multikeysorter(map {($_->{spec}, $_->{strspec} // ())} $lsds->@*);
 
   # Sorting cache to shortcut expensive UCA keygen, per sorting field
   my @cache;
@@ -4372,6 +4380,16 @@ sub sort_list {
 
     push @collateobjs, [$cobj, \%fc];
   }
+
+  # UCA sort key for the value of sorting field $i
+  my $strkey = sub {
+    my ($i, $sortfield) = @_;
+    return $cache[$i]{$sortfield} //= do {
+      my ($cobj, $fc) = $collateobjs[$i]->@*;
+      $cobj->change($fc->%*);
+      $cobj->getSortKey($sortfield);
+    };
+  };
 
   # Sort::Key sort key extractor called on each element of array to be sorted and
   # returns an array of the sorting keys for each sorting field.
@@ -4393,13 +4411,13 @@ sub sort_list {
         # normalise all strings to a large int so that they sort after real ints
         # as a fallback
         push @d, looks_like_number($sortfield) ? $sortfield : 2000000000;
+        # ... and sort them among themselves if they can be fallback strings
+        if ($lsds->[$i]{strspec}) {
+          push @d, looks_like_number($sortfield) ? '' : $strkey->($i, $sortfield);
+        }
       }
       else {
-        push @d, $cache[$i]{$sortfield} //= do {
-          my ($cobj, $fc) = $collateobjs[$i]->@*;
-          $cobj->change($fc->%*);
-          $cobj->getSortKey($sortfield);
-        };
+        push @d, $strkey->($i, $sortfield);
       }
     }
     return @d;
--- a/lib/Biber/DataModel.pm
+++ b/lib/Biber/DataModel.pm
@@ -334,7 +334,9 @@ sub new {
   # Mapping of sorting fields to Sort::Key sort data types which are not 'str'
   $self->{sortdataschema} = sub {
     my $f = shift;
-    if (first {$f eq $_} ('intciteorder', 'citeorder', 'citecount', $self->{helpers}{integers}->@*)) {
+    if (first {$f eq $_} ('intciteorder', 'citeorder', 'citecount',
+                          'labelyear', 'labelmonth', 'labelday',
+                          $self->{helpers}{integers}->@*)) {
       return 'int';
     }
     else {
```

With this change the lists are

```
yr: y3 y5 y1 y2 y4 n1 n2 n3
ly: y3 y5 y1 y2 y4 n1 n2 n3
yt: y3 y5 y1 y2 y4 n2 n3 n1
```

All tests in `t/` pass with this patch, including the end-to-end tests run with `BIBER_DEV_TESTS=1` (`t/sorting.t` checks the sort data schema of `nyt`, which is unchanged, and the sort key of an entry with a `labelyear`/`labelmonth`/`labelday` template).
