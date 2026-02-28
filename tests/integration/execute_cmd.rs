#![allow(deprecated)]

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use assert_cmd::Command;
use predicates::prelude::*;

fn create_temp_gram_file(prefix: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after epoch")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("{prefix}-{nanos}.gram"));
    fs::write(&path, "(test:Node)").expect("should write temp gram file");
    path
}

#[test]
fn execute_succeeds_with_existing_file() {
    let path = create_temp_gram_file("crossfold-execute-success");
    let mut cmd = Command::cargo_bin("crossfold").expect("binary should build");
    cmd.arg("execute")
        .arg(&path)
        .assert()
        .success()
        .stdout(predicate::str::contains("execute"));
    fs::remove_file(path).expect("should remove temp file");
}

#[test]
fn execute_fails_with_missing_file() {
    let mut cmd = Command::cargo_bin("crossfold").expect("binary should build");
    cmd.arg("execute")
        .arg("/tmp/does-not-exist-crossfold-test.gram")
        .assert()
        .failure()
        .stderr(predicate::str::contains("no such file"));
}
