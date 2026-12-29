//! Behaviour required by RFC 7240, including the examples in its text.
use prefer_header::{Applied, Handling, Preferences, Return};
use proptest::prelude::*;
use std::time::Duration;

#[test]
fn examples_from_section_2() {
    // An empty value and a missing one mean the same thing.
    for same in ["foo; bar", "foo; bar=\"\"", "foo=\"\"; bar", "foo=; bar="] {
        assert_eq!(
            Preferences::parse(same),
            Preferences::parse("foo; bar"),
            "{same}"
        );
    }
    let split = Preferences::parse_all(["respond-async, wait=100", "handling=lenient"]);
    assert_eq!(
        split,
        Preferences::parse("respond-async, wait=100, handling=lenient")
    );
    assert_eq!(split.wait(), Some(Duration::from_secs(100)));
    assert_eq!(split.handling(), Some(Handling::Lenient));
}

#[test]
fn the_first_of_a_repeated_preference_wins() {
    let prefer = Preferences::parse("return=minimal, RETURN=representation");
    assert_eq!(prefer.len(), 1);
    assert_eq!(prefer.return_preference(), Some(Return::Minimal));
}

#[test]
fn malformed_members_do_not_affect_their_neighbours() {
    let bad = [
        "",
        " ",
        "=x",
        "a b",
        "a=\"open",
        "a=\"x\"y",
        "a=b c",
        "a; b c",
        "ñ",
        "a=\"\u{1}\"",
    ];
    for bad in bad {
        let before = Preferences::parse(&format!("respond-async, {bad}"));
        assert!(before.respond_async(), "{bad:?}");
        assert_eq!(before.len(), 1, "{bad:?}");
    }
    assert!(Preferences::parse("a b, respond-async").respond_async());
}

#[test]
fn separators_inside_quotes_are_text() {
    let prefer = Preferences::parse(r#"note="a, b; c=\"d\\\"", wait=1"#);
    assert_eq!(prefer.get("note").unwrap().value(), Some(r#"a, b; c="d\""#));
    assert_eq!(prefer.wait(), Some(Duration::from_secs(1)));
}

#[test]
fn wait_only_accepts_whole_seconds() {
    for bad in [
        "wait",
        "wait=-1",
        "wait=+1",
        "wait=1.5",
        "wait=x",
        "wait=99999999999999999999",
    ] {
        assert_eq!(Preferences::parse(bad).wait(), None, "{bad}");
    }
    assert_eq!(Preferences::parse("wait = 0").wait(), Some(Duration::ZERO));
}

#[test]
fn unregistered_values_are_not_guessed() {
    let prefer = Preferences::parse("return=everything, handling=maybe");
    assert_eq!(prefer.return_preference(), None);
    assert_eq!(prefer.handling(), None);
    assert_eq!(prefer.get("return").unwrap().value(), Some("everything"));
}

#[test]
fn applied_quotes_when_needed_and_rejects_header_injection() {
    let applied = Applied::new().custom("note", Some("a \"b\"")).unwrap();
    assert_eq!(applied.to_string(), r#"note="a \"b\"""#);
    assert!(
        Applied::new()
            .custom("note", Some("a\r\nSet-Cookie: x=1"))
            .is_err()
    );
    assert!(Applied::new().custom("", None).is_err());
    let twice = Applied::new()
        .wait(Duration::from_secs(1))
        .wait(Duration::from_secs(2));
    assert_eq!(twice.to_string(), "wait=2");
}

proptest! {
    #[test]
    fn parsing_never_panics(input in ".{0,200}") {
        let _ = Preferences::parse(&input);
    }

    #[test]
    fn printing_and_parsing_round_trip(input in "[a-c=;,\"\\\\ \t]{0,60}") {
        let once = Preferences::parse(&input);
        prop_assert_eq!(&Preferences::parse(&once.to_string()), &once);
    }
}
