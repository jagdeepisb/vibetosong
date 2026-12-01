use serde_json::{Value, json};
use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn run(args: &[&str], input: &[u8]) -> Output {
    let mut process = Command::new(env!("CARGO_BIN_EXE_vibetosong"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    process.stdin.take().unwrap().write_all(input).unwrap();
    process.wait_with_output().unwrap()
}

fn result(output: &Output) -> Value {
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["tool_version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(result["schema_version"], 1);
    result
}

#[test]
fn parse_preserves_utf8_and_source_lines() {
    let output = run(
        &["parse", "--format", "json"],
        "Un début\r\n\r\n[ Refrain ]\r\nਪਿਆਰ\r\n[fragments\r\n".as_bytes(),
    );
    assert!(output.status.success());
    let data = result(&output);
    assert_eq!(data["results"]["sections"][0]["label"], Value::Null);
    assert_eq!(data["results"]["sections"][1]["label"], "Refrain");
    assert_eq!(
        data["results"]["sections"][1]["lines"][0],
        json!({"source_line": 4, "text": "ਪਿਆਰ"})
    );
    assert_eq!(data["warnings"].as_array().unwrap().len(), 2);
}

#[test]
fn repetition_locates_matching_lines_and_sections() {
    let output = run(&["repetition", "--input", "examples/porch-light.txt"], b"");
    assert!(output.status.success());
    let data = result(&output);
    assert_eq!(
        data["results"]["repeated_sections"][0]["section_lines"],
        json!([5, 13])
    );
    assert_eq!(
        data["results"]["repeated_lines"][1]["source_lines"],
        json!([6, 14])
    );
    assert_eq!(data["results"]["word_frequency"]["porch"], 2);
    assert_eq!(data["results"]["lyric_line_count"], 8);
}

#[test]
fn validation_checks_required_nonempty_sections() {
    let args = [
        "validate",
        "--require",
        "  final  chorus ",
        "--require",
        "Bridge",
    ];
    let output = run(&args, b"[Final Chorus]\nLights on.\n[Bridge]\n");
    assert_eq!(output.status.code(), Some(1));
    let data = result(&output);
    assert_eq!(data["status"], "invalid");
    assert_eq!(data["results"]["missing_sections"], json!(["Bridge"]));
    let done = run(&args, b"[Final Chorus]\nLights on.\n[Bridge]\nHere now.\n");
    assert!(done.status.success());
    assert_eq!(result(&done)["results"]["valid"], true);
}

#[test]
fn formatting_keeps_words_and_cleans_spacing() {
    let output = run(
        &["format", "--style", "plain"],
        "\u{feff}[ Verse ]\r\n  Say “yes”  \r\n\r\n\r\n[Chorus]\r\nRepeat.\r\n".as_bytes(),
    );
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "[Verse]\nSay “yes”\n\n[Chorus]\nRepeat.\n"
    );
}

#[test]
fn empty_and_invalid_input_have_documented_results() {
    let empty = run(&["parse"], b"  \n");
    assert_eq!(result(&empty)["results"]["sections"], json!([]));
    assert_eq!(result(&empty)["warnings"].as_array().unwrap().len(), 1);
    let invalid = run(&["validate"], b"");
    assert_eq!(invalid.status.code(), Some(1));
    let malformed = run(&["parse"], &[255, 0]);
    assert_eq!(malformed.status.code(), Some(2));
    assert_eq!(
        result(&malformed)["errors"],
        json!(["Input must be UTF-8."])
    );
    let oversized = run(&["parse"], &vec![b'a'; 256 * 1024 + 1]);
    assert_eq!(oversized.status.code(), Some(2));
    assert!(
        result(&oversized)["errors"][0]
            .as_str()
            .unwrap()
            .contains("limit")
    );
}

#[cfg(unix)]
#[test]
fn native_file_paths_can_contain_non_utf8_bytes() {
    use std::{ffi::OsString, fs, os::unix::ffi::OsStringExt};

    let name = format!("vibetosong-{}-lyric-", std::process::id());
    let mut bytes = name.into_bytes();
    bytes.push(0xff);
    let path = std::env::temp_dir().join(OsString::from_vec(bytes));
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)
        .unwrap()
        .write_all(b"[Verse]\nKeep the porch light on.\n")
        .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_vibetosong"))
        .args(["parse", "--input"])
        .arg(&path)
        .output();
    fs::remove_file(path).unwrap();
    let output = output.unwrap();

    assert!(output.status.success());
    assert_eq!(result(&output)["results"]["sections"][0]["label"], "Verse");

    let invalid_command = Command::new(env!("CARGO_BIN_EXE_vibetosong"))
        .arg(OsString::from_vec(vec![0xff]))
        .output()
        .unwrap();
    assert_eq!(invalid_command.status.code(), Some(2));
    assert_eq!(result(&invalid_command)["status"], "error");
}
