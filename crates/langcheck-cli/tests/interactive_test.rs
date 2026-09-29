//! Integration test for the interactive mode (`-i`).
//!
//! Drives the binary through stdin and checks the rendered diagnostics.

use std::io::Write;
use std::process::{Command, Stdio};

/// Runs `lang-check -i` with `input` on stdin and returns stdout.
fn run_interactive(input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lang-check"))
        .arg("-i")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("lang-check starts");

    child
        .stdin
        .as_mut()
        .expect("stdin is piped")
        .write_all(input.as_bytes())
        .expect("write stdin");

    let output = child.wait_with_output().expect("wait for lang-check");
    assert!(
        output.status.success(),
        "interactive mode failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("stdout is UTF-8")
}

#[test]
fn interactive_reports_english_word_order() {
    let stdout = run_interactive("the car blue\n:quit\n");
    assert!(
        stdout.contains("en/word-order/adjective-placement"),
        "missing rule in: {stdout}"
    );
    assert!(
        stdout.contains("blue car"),
        "missing suggestion in: {stdout}"
    );
}

#[test]
fn interactive_lang_command_fixes_language() {
    let stdout = run_interactive(":lang fr\nc'est tres bien\n:quit\n");
    assert!(stdout.contains("language set to fr"), "missing: {stdout}");
    assert!(
        stdout.contains("fr/spelling/tres"),
        "missing rule in: {stdout}"
    );
}

#[test]
fn interactive_quit_without_input_exits_cleanly() {
    let stdout = run_interactive(":quit\n");
    assert!(
        stdout.contains("lang-check interactive"),
        "missing banner: {stdout}"
    );
}

#[test]
fn interactive_help_lists_commands() {
    let stdout = run_interactive(":help\n:quit\n");
    for command in [":lang", ":spell", ":help", ":quit"] {
        assert!(stdout.contains(command), "help missing {command}: {stdout}");
    }
}
