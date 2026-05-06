use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn help_prints_usage() {
    let mut cmd = Command::cargo_bin("xl2data").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("exports selected sheets"));
}

#[test]
fn version_prints_package_version() {
    let mut cmd = Command::cargo_bin("xl2data").unwrap();
    cmd.arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn missing_input_file_is_validation_error() {
    let mut cmd = Command::cargo_bin("xl2data").unwrap();
    cmd.args(["-f", "does-not-exist.xlsx", "-o", "out.csv"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("input file does not exist"));
}
