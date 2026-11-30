//! BB-029 quirk switches and other API behaviour.

use latex_recode::{Normalization, RecodeData, RecodeOptions, Recoder};

fn nfc(s: &str) -> String {
    Normalization::Nfc.apply(s)
}

#[test]
fn biber_2_23_decoding() {
    let r = Recoder::builtin("base", "base", RecodeOptions::default());
    // BB-029: TeX specials stay macros, `{}` ends symbol macros
    assert_eq!(r.decode("\\textdollar{}5"), "\\textdollar{}5");
    assert_eq!(r.decode("\\textampersand x"), "\\textampersand x");
    assert_eq!(
        nfc(&r.decode("\\pounds{}7 \\pounds {}7")),
        "\u{a3}7 \u{a3}{}7"
    );
    assert_eq!(r.decode("\\ss{}x"), "\u{df}x");
    // \char: braces, backslash, controls and non-characters stay
    assert_eq!(
        r.decode("\\char\"7B \\char92 \\char'11 \\char65"),
        "\\char\"7B \\char92 \\char'11 A"
    );
    assert_eq!(r.decode("\\char\"FDD0"), "\u{fdd0}");
    // \ding takes a decimal code
    assert_eq!(r.decode("\\ding{42}"), "\\ding{42}"); // (dings are in the full set)
    // the tie accent spans two letters
    assert_eq!(nfc(&r.decode("\\t{oo}")), "o\u{361}o");
    // the endash in C\textendash118/07
    assert_eq!(r.decode("C\\textendash118/07"), "C\u{2013}118/07");
}

#[test]
fn normalisation_options() {
    let r = Recoder::builtin("base", "base", RecodeOptions::BIBER);
    assert_eq!(r.decode("\\'e"), "e\u{301}");
    assert_eq!(r.decode_with("\\'e", Normalization::Nfc), "\u{e9}");
    assert_eq!(r.decode_with("\\'{\\i}", Normalization::None), "\u{ed}");
    assert!(!r.decode_may_change("plain text é"));
    assert!(r.decode_may_change("a {b}"));
}

#[test]
fn null_sets() {
    let r = Recoder::builtin("null", "null", RecodeOptions::BIBER);
    // The null decode set turns decoding off (after the \\hbox step), and
    // the result is not normalised.
    assert_eq!(r.decode("{I} \\i \\hbox {x}"), "{I} \\i \\hbox{x}");
    assert_eq!(r.decode("e\u{301}"), "e\u{301}");
    assert_eq!(r.encode("ı é"), "ı é");
}

#[test]
fn custom_data_errors() {
    assert!(
        RecodeData::from_xml(
            "<texmap><maps type='letters' set='x'><map><from>a</from></map></maps></texmap>"
        )
        .is_err()
    );
    assert!(RecodeData::from_xml("not xml").is_err());
    let d = RecodeData::from_xml("<other/>").unwrap();
    assert!(d.raw().blocks.is_empty());
}

#[test]
fn set_attribute_split() {
    use latex_recode::xmldata::split_sets;
    assert_eq!(split_sets("base,full"), ["base", "full"]);
    assert_eq!(split_sets(" base , full ,"), [" base", "full"]);
    assert_eq!(split_sets(",x"), ["", "x"]);
}
