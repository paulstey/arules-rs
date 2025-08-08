use assert_cmd::Command;
use serde_json::Value;

#[test]
fn cli_max_k_1_produces_no_rules() {
    let data = [
        "a,b",
        "a,c",
        "b,c",
        "a,b",
    ].join("\n");

    let mut cmd = Command::cargo_bin("arules").unwrap();
    let output = cmd
        .arg("--minsup").arg("2")
        .arg("--minconf").arg("0.5")
        .arg("--max-k").arg("1")
        .write_stdin(data)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let v: Value = serde_json::from_slice(&output).expect("valid JSON");
    let arr = v.as_array().unwrap();
    assert!(arr.is_empty(), "no rules when only singletons are mined");
}
