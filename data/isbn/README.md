# ISBN range data

`RangeMessage.xml` is the ISBN International range file, used for ISBN validation, ISBN-10/13 conversion and hyphenation (`--isbn-normalise`).

- **Provenance:** copied verbatim from the CPAN distribution Business-ISBN-Data **20261128.001**. That is the version bundled in the TeX Live biber 2.24 binary (checked 2026-12-06), and the two files are byte-identical. MessageDate: Sat, 28 Nov 2026 12:17:07 UTC. (bibers up to 2.24.0 used 20260218.001, biber 2.22's copy.)
- **sha256:** `43e253fe3a12c692871ae5839ac82aee4125b3d3b12e7c52cbc69ff431120c55`
- **Licence:** Business-ISBN-Data distributes this file under the Artistic License 2.0. The data originates from ISBN International (https://www.isbn-international.org/range_file_generation).
- **Why pinned:** hyphenation output depends on the range data, so byte-compatibility with biber requires the snapshot its binaries bundle. It is compiled into the binary at build time, so no network access is needed to build or run bibers.
- **Override:** like biber, bibers honours the `ISBN_RANGE_MESSAGE` environment variable to load a newer range file at run time.
- **Updating:** when following a newer biber release, replace the file with the one that release's binaries bundle (look in the unpacked PAR cache, `$(biber --cache)/inc/lib/Business/ISBN/RangeMessage.xml`; plk may re-tag a release to bump it, as for 2.24), pin the same Business-ISBN-Data in `tools/oracle/deps.pinned`, regenerate `crates/perl-compat/tests/data/isbn_vectors.json` and update this README.
