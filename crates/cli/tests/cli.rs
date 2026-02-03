use json5_fmt_core::{format, FormatOptions};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn bin_path() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_json5-fmt"))
}

fn temp_dir(name: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!(
        "json5_fmt_cli_it_{}_{}_{}",
        name,
        std::process::id(),
        id
    ))
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(bin_path()).args(args).output().unwrap()
}

#[test]
fn usage_error_unknown_option() {
    let output = run(&["--nope"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn help_exits_zero() {
    let output = run(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn help_short_exits_zero() {
    let output = run(&["-h"]);
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn version_exits_zero() {
    let output = run(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn version_short_exits_zero() {
    let output = run(&["-v"]);
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn check_success_exit_zero() {
    let dir = temp_dir("check_ok");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let file = dir.join("one.json");
    let formatted = format(r#"{"a":1}"#, Some(FormatOptions::json())).unwrap();
    fs::write(&file, formatted).unwrap();

    let output = run(&[file.to_string_lossy().as_ref()]);
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Valid:"));
    assert!(stdout.contains(&file.display().to_string()));
    assert!(stdout.contains("Needs fix:"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_outputs_valid_and_needs_fix_order() {
    let dir = temp_dir("check_mixed");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let valid = dir.join("valid.json");
    let needs = dir.join("needs.json");
    let formatted = format(r#"{"a":1}"#, Some(FormatOptions::json())).unwrap();
    fs::write(&valid, formatted).unwrap();
    fs::write(&needs, r#"{"b":1}"#).unwrap();

    let output = run(&[
        valid.to_string_lossy().as_ref(),
        needs.to_string_lossy().as_ref(),
    ]);
    assert_eq!(output.status.code(), Some(1));

    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<_> = stdout.lines().collect();
    let valid_idx = lines.iter().position(|l| *l == "Valid:").unwrap();
    let needs_idx = lines.iter().position(|l| *l == "Needs fix:").unwrap();
    assert!(valid_idx < needs_idx);
    assert_eq!(lines[valid_idx + 1], valid.display().to_string());
    assert_eq!(lines[needs_idx + 1], needs.display().to_string());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn fix_success_writes_file() {
    let dir = temp_dir("fix_ok");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let file = dir.join("one.json");
    fs::write(&file, r#"{"a":1}"#).unwrap();

    let output = run(&["--fix", file.to_string_lossy().as_ref()]);
    assert_eq!(output.status.code(), Some(0));

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(&file.display().to_string()));

    let actual = fs::read_to_string(&file).unwrap();
    let expected = format(r#"{"a":1}"#, Some(FormatOptions::json())).unwrap();
    assert_eq!(actual, expected);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn fix_short_flag_writes_file() {
    let dir = temp_dir("fix_short_ok");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let file = dir.join("one.json");
    fs::write(&file, r#"{"a":1}"#).unwrap();

    let output = run(&["-f", file.to_string_lossy().as_ref()]);
    assert_eq!(output.status.code(), Some(0));

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(&file.display().to_string()));

    let actual = fs::read_to_string(&file).unwrap();
    let expected = format(r#"{"a":1}"#, Some(FormatOptions::json())).unwrap();
    assert_eq!(actual, expected);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn fix_is_atomic_on_parse_error() {
    let dir = temp_dir("fix_error");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let good = dir.join("good.json");
    let bad = dir.join("bad.json");
    let good_input = r#"{"a":1}"#;
    let bad_input = r#"{"a":}"#;
    fs::write(&good, good_input).unwrap();
    fs::write(&bad, bad_input).unwrap();

    let output = run(&[
        "--fix",
        good.to_string_lossy().as_ref(),
        bad.to_string_lossy().as_ref(),
    ]);
    assert_eq!(output.status.code(), Some(1));

    let good_after = fs::read_to_string(&good).unwrap();
    let bad_after = fs::read_to_string(&bad).unwrap();
    assert_eq!(good_after, good_input);
    assert_eq!(bad_after, bad_input);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn nearest_config_is_used() {
    let dir = temp_dir("config_nearest");
    let nested = dir.join("nested");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&nested).unwrap();

    let parent_config = dir.join(".prettierrc");
    fs::write(&parent_config, r#"{"printWidth":5,"useTabs":false}"#).unwrap();

    let file = nested.join("one.json");
    fs::write(&file, r#"{"a":1,"b":2,"c":3}"#).unwrap();

    let output = run(&["--fix", file.to_string_lossy().as_ref()]);
    assert_eq!(output.status.code(), Some(0));

    let formatted = fs::read_to_string(&file).unwrap();
    assert!(formatted.contains("\n  \"a\""));

    let nested_config = nested.join(".prettierrc");
    fs::write(&nested_config, r#"{"printWidth":5,"useTabs":true}"#).unwrap();
    fs::write(&file, r#"{"a":1,"b":2,"c":3}"#).unwrap();

    let output = run(&["--fix", file.to_string_lossy().as_ref()]);
    assert_eq!(output.status.code(), Some(0));

    let formatted = fs::read_to_string(&file).unwrap();
    assert!(formatted.contains("\n\t\"a\""));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn invalid_json_reports_message() {
    let dir = temp_dir("invalid_json");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let file = dir.join("bad.json");
    fs::write(&file, r#"{"a":}"#).unwrap();

    let output = run(&[file.to_string_lossy().as_ref()]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Invalid json files"));

    let _ = fs::remove_dir_all(&dir);
}
