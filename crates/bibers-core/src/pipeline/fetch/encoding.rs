//! Strict decoding of data source files in a Perl `Encode` encoding
//! (`slurp_switchr`, Utils.pm:171: `decode($encoding, $bytes, FB_CROAK)`
//! of the whole file, since biber 2.23).

use perl_compat::encoding::{Lookup, lookup};

/// Decode `bytes` in the Perl encoding `name`, failing on any byte sequence
/// that is invalid in it. The error is Encode's message without perl's
/// location (biber appends ` at FILE line N.`; docs/compat.md DC-046).
pub fn decode(bytes: &[u8], name: &str) -> Result<String, String> {
    match lookup(name) {
        Lookup::Found(e) => e.decode_croak(bytes),
        Lookup::Unsupported(c) => Err(format!(
            "Encoding '{c}' is not supported by bibers (docs/compat.md DC-034)"
        )),
        Lookup::Unknown => Err(format!("Unknown encoding '{name}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_strictness() {
        assert_eq!(decode(b"a\xe9", "latin1").unwrap(), "a\u{e9}");
        assert_eq!(decode(b"\xa4", "latin9").unwrap(), "\u{20ac}");
        assert_eq!(decode(b"\x80", "cp1252").unwrap(), "\u{20ac}");
        assert!(decode(b"\x81", "cp1252").is_err());
        assert!(decode(b"\xe9", "UTF-8").is_err());
        assert!(decode(b"\xe9", "ascii").is_err());
        assert_eq!(decode(b"\xb1", "latin2").unwrap(), "\u{105}");
        assert!(decode(b"x", "nonsense").is_err());
        assert_eq!(decode(b"\x82\xa0", "sjis").unwrap(), "\u{3042}");
        assert_eq!(decode(b"\xff\xfea\x00", "UTF-16").unwrap(), "a");
        assert_eq!(
            decode(b"a\x82", "sjis").unwrap_err(),
            "invalid data at byte 1"
        );
        assert_eq!(decode(b"a\xef\xb7\x91", "utf8").unwrap(), "a\u{fdd1}");
        assert!(decode(b"a\xef\xb7\x91", "UTF-8").is_err());
        assert!(decode(b"a\xc3", "utf8").is_err());
    }
}
