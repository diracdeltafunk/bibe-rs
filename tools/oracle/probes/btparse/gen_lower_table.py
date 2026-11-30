#!/usr/bin/env python3
"""Generate crates/btparse/src/lower_table.rs from lower_ranges.txt
(the output of scan_lower.pl).

Usage: python3 tools/oracle/probes/btparse/gen_lower_table.py
"""
import os

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, '..', '..', '..', '..'))
ranges = [(0x61, 0x7A)]
for line in open(os.path.join(here, 'lower_ranges.txt')):
    line = line.strip()
    if not line:
        continue
    lo, hi = (int(x, 16) for x in line.split('-'))
    ranges.append((lo, hi))
ranges.sort()
out = [
    '//! Code points btparse treats as lower-case when deciding whether a name',
    '//! token belongs to the "von" part (spec §6.3).',
    '//!',
    '//! Generated from an exhaustive black-box scan of Text::BibTeX 1.00',
    '//! (`tools/oracle/probes/btparse/scan_lower.pl` → `lower_ranges.txt`,',
    '//! then `gen_lower_table.py`), plus ASCII `a`-`z`. The set equals',
    '//! General_Category=Ll of Unicode 16.0 restricted to NFC-stable code',
    '//! points. Do not edit by hand.',
    '',
    '/// Inclusive, sorted, non-overlapping ranges.',
    'pub(crate) static LOWER_RANGES: &[(u32, u32)] = &[',
]
out += ['    (0x%04X, 0x%04X),' % r for r in ranges]
out += ['];', '']
open(os.path.join(root, 'crates', 'btparse', 'src', 'lower_table.rs'), 'w').write('\n'.join(out))
