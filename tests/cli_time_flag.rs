use assert_cmd::Command;
use serde_json::Value;
use predicates::str;

#[test]
fn cli_time_flag_emits_stderr_and_valid_json() {
    let data = ["a,b,c", "a,b", "a,c"].join("\n");

    let mut cmd = Command::cargo_bin("arules").unwrap();
    let assert = cmd
        .arg("--minsup").arg("2")
        .arg("--minconf").arg("0.5")
        .arg("--time")
        .write_stdin(data)
        .assert()
        .success()
        .stderr(str::contains("Elapsed:"));

    // stdout should be valid JSON array
    let stdout = assert.get_output().stdout.clone();
    let v: Value = serde_json::from_slice(&stdout).expect("valid JSON on stdout");
    assert!(v.as_array().is_some());
}
