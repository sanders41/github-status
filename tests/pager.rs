#![cfg(windows)]

use std::process::Command;

#[test]
fn rejects_pager_options_on_windows() {
    for subcommand in [
        "active-maintenance",
        "all-incidents",
        "all-scheduled-maintenances",
        "component",
        "status",
        "summary",
        "unresolved-incidents",
        "upcoming-maintenance",
    ] {
        for flag in ["--pager", "-p"] {
            let output = Command::new(env!("CARGO_BIN_EXE_github-status"))
                .args([subcommand, flag])
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(!output.status.success(), "{subcommand} {flag} succeeded");
            assert!(
                stderr.contains("Paging is unavailable on Windows"),
                "{subcommand} {flag}: {stderr}"
            );
            assert!(
                output.stdout.is_empty(),
                "{subcommand} {flag} printed a report"
            );
        }
    }
}
