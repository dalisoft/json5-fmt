use json5_fmt_core::error::ParseError;
use json5_fmt_core::{format, FormatOptions};

fn format_with(options: FormatOptions, input: &str) -> String {
    format(input, Some(options)).unwrap()
}

#[test]
fn golden_json_object_and_array() {
    let object = r#"{"a":1,"b":2}"#;
    let array = r#"[1,2,3]"#;

    let object_out = format_with(FormatOptions::json(), object);
    let array_out = format_with(FormatOptions::json(), array);

    assert_eq!(object_out, "{ \"a\": 1, \"b\": 2 }\n");
    assert_eq!(array_out, "[1, 2, 3]\n");
}

#[test]
fn golden_json_unicode_escape_preserved() {
    let input = r#"{"u":"\\u2764"}"#;
    let output = format_with(FormatOptions::json(), input);
    assert_eq!(output, "{ \"u\": \"\\\\u2764\" }\n");
}

#[test]
fn golden_jsonc_trailing_comment() {
    let input = "{\n\"a\":1 //c\n}";
    let output = format_with(FormatOptions::jsonc(), input);
    assert_eq!(output, "{\n  \"a\": 1 //c\n}\n");
}

#[test]
fn golden_json5_features() {
    let input = r#"{unquoted:'text',"hex":0xFF,"inf":Infinity,"nan":NaN,}"#;
    let output = format_with(FormatOptions::json5(), input);
    assert_eq!(
        output,
        "{ unquoted: 'text', \"hex\": 0xFF, \"inf\": Infinity, \"nan\": NaN }\n"
    );
}

#[test]
fn golden_jsona_annotation() {
    let input = "{@doc a:1}";
    let output = format_with(FormatOptions::jsona(), input);
    assert_eq!(output, "@doc\n{ a: 1 }\n");
}

#[test]
fn json_rejects_comments_and_unquoted_keys() {
    let comment = "{\n\"a\":1 //c\n}";
    let unquoted = "{a:1}";

    let err = format(comment, Some(FormatOptions::json())).unwrap_err();
    assert!(matches!(err, ParseError::CommentsNotAllowed(_)));

    let err = format(unquoted, Some(FormatOptions::json())).unwrap_err();
    assert!(matches!(err, ParseError::UnquotedKeyNotAllowed(_)));
}

#[test]
fn json_rejects_trailing_commas_and_single_quotes() {
    let trailing = r#"{"a":1,}"#;
    let single = r#"{'a':1}"#;

    let err = format(trailing, Some(FormatOptions::json())).unwrap_err();
    assert!(matches!(err, ParseError::TrailingCommaNotAllowed(_)));

    let err = format(single, Some(FormatOptions::json())).unwrap_err();
    assert!(matches!(err, ParseError::SingleQuoteNotAllowed(_)));
}

#[test]
fn jsonc_rejects_trailing_commas() {
    let trailing = r#"{"a":1,}"#;
    let err = format(trailing, Some(FormatOptions::jsonc())).unwrap_err();
    assert!(matches!(err, ParseError::TrailingCommaNotAllowed(_)));
}
