use assert_cmd::Command;
use serde_json::Value;

#[test]
fn cli_respects_custom_delimiter() {
    // Use semicolon-separated items
    let data = ["a;b;c", "a;b", "a;c"].join("\n");

    let mut cmd = Command::cargo_bin("arules").unwrap();
    let output = cmd
        .arg("--delimiter").arg(";")
        .arg("--minsup").arg("2")
        .arg("--minconf").arg("0.5")
        .write_stdin(data)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let v: Value = serde_json::from_slice(&output).expect("valid JSON");
    let arr = v.as_array().unwrap();

    // We should see a -> b rule when both appear together 2 out of 3 times (>= 0.5 conf)
    let has_a_to_b = arr.iter().any(|rule| {
        let ant: Vec<&str> = rule["antecedent"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        let con: Vec<&str> = rule["consequent"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        ant == ["a"] && con == ["b"]
    });
    assert!(has_a_to_b, "expected rule using custom delimiter");
}
