// SPDX-License-Identifier: MIT OR Apache-2.0
//! `agentlife-hidden` gives back the exit code of what it ran, which is the reason it exists.

#![cfg(windows)]

use std::process::Command;

fn hidden(args: &[&std::ffi::OsStr]) -> Option<i32> {
    Command::new(env!("CARGO_BIN_EXE_agentlife-hidden"))
        .args(args)
        .status()
        .expect("run agentlife-hidden")
        .code()
}

#[test]
fn the_exit_code_of_a_script_in_a_directory_with_a_space_comes_back() {
    let dir = tempfile::tempdir().expect("temp dir");
    let sub = dir.path().join("a b");
    std::fs::create_dir(&sub).expect("subdir");
    let script = sub.join("x.cmd");
    std::fs::write(
        &script,
        "@echo off\r\necho %1>\"%~dp0ran.txt\"\r\nexit /b 3\r\n",
    )
    .expect("write");
    assert_eq!(hidden(&[script.as_os_str(), "word".as_ref()]), Some(3));
    let ran = std::fs::read_to_string(sub.join("ran.txt")).expect("the script ran");
    assert_eq!(ran.trim(), "word");
    assert_eq!(
        hidden(&["cmd.exe".as_ref(), "/c".as_ref(), "exit 0".as_ref()]),
        Some(0)
    );
}

#[test]
fn nothing_to_run_is_125() {
    assert_eq!(hidden(&[]), Some(125));
    assert_eq!(hidden(&["agentlife-no-such-program".as_ref()]), Some(125));
}
