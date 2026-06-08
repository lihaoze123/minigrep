use std::{fs, process::Command};

fn write_temp_file(name: &str, contents: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("minigrep_{name}_{}", std::process::id()));
    fs::write(&path, contents).unwrap();
    path
}

#[test]
fn test_args_len() {
    let output = Command::new(env!("CARGO_BIN_EXE_minigrep"))
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("参数大小不符"));
}

#[test]
fn test_output_matched_lines() {
    let file = write_temp_file(
        "matched_lines",
        "Are you nobody, too?\nThen there's a pair of us.\nHow dreary to be somebody!\n",
    );

    let output = Command::new(env!("CARGO_BIN_EXE_minigrep"))
        .arg("to")
        .arg(&file)
        .output()
        .unwrap();

    fs::remove_file(file).unwrap();

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "0 line, Are you nobody, \x1b[31mto\x1b[0mo?\n2 line, How dreary \x1b[31mto\x1b[0m be somebody!\n"
    );
}

#[test]
fn test_output_empty_when_not_found() {
    let file = write_temp_file("not_found", "abc\ndef\n");

    let output = Command::new(env!("CARGO_BIN_EXE_minigrep"))
        .arg("xyz")
        .arg(&file)
        .output()
        .unwrap();

    fs::remove_file(file).unwrap();

    assert!(output.status.success());
    assert!(output.stdout.is_empty());
}
