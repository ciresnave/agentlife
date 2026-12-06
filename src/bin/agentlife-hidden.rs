// SPDX-License-Identifier: MIT OR Apache-2.0
//! `agentlife-hidden <program> [args...]`: runs the program with no console window and exits with
//! its exit code. The scheduled tasks that stay open and show nothing a person reads register this
//! (CireSnave 2026-12-05: "should be run hidden"). `conhost.exe --headless` also hides, but exits 0
//! whatever its child exits (measured 2026-12-05), which disables a task's `RestartOnFailure`.
//!
//! A GUI-subsystem program, so Task Scheduler opens no window for it either. Exit 125 when no
//! program was given or it cannot be started.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::{Command, ExitCode};

const CANNOT_RUN: i32 = 125;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let Some(program) = args.next() else {
        return ExitCode::from(CANNOT_RUN as u8);
    };
    let mut command = Command::new(program);
    command.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let code = command
        .status()
        .ok()
        .and_then(|s| s.code())
        .unwrap_or(CANNOT_RUN);
    // The whole 32-bit code: Task Scheduler records it, and `ExitCode` would keep only 8 bits.
    std::process::exit(code)
}
