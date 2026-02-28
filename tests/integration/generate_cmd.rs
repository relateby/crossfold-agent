#![allow(deprecated)]

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn generate_succeeds_with_goal() {
    let mut cmd = Command::cargo_bin("crossfold").expect("binary should build");
    cmd.arg("generate")
        .arg("--goal")
        .arg("hello world")
        .assert()
        .success()
        .stdout(predicate::str::contains("generate"));
}

#[test]
fn generate_fails_with_empty_goal() {
    let mut cmd = Command::cargo_bin("crossfold").expect("binary should build");
    cmd.arg("generate")
        .arg("--goal")
        .arg("")
        .assert()
        .failure()
        .stderr(predicate::str::contains("goal must not be empty"));
}
