# RELAX NG schemas

`bcf.rng` (the biblatex control file) and `config.rng` (the biber config file) are the schemas biber 2.23 validates against with `--validate-control` and `--validate-config` (docs/compat.md DC-033). bibers compiles them into the binary (`bibers-core::xmlcheck`) and validates with the `relaxng` crate.

- **Provenance:** copied verbatim from biber 2.23 (`vendor/biber/data/schemata/`, tag `v2.23`).
- **sha256:** `bcf.rng` `6818cd1daef5aaa2e30464aef2acf5b5a84e6b6d23081bcdd1e38f8b40277452`, `config.rng` `87ff75f2a0c3978c59a2d2986acd648743be031dcef87c629e8231260ed9bef0`.
- **Licence:** Artistic License 2.0 (part of biber).
- **Updating:** when following a newer biber release, replace the files with that release's copies and update this README.
