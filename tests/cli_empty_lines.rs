use assert_cmd::Command;
use serde_json::Value;

#[test]
fn cli_ignores_empty_and_whitespace_lines() {
    // Include empty lines and extra spaces; duplicate items in a line should be deduped
    let data = [
        "  a,  b , c  ",
        "",
        "a, b",
        "   ",
        "a ,  c  , a",
    ].join("\n");

    let mut cmd = Command::cargo_bin("arules").unwrap();
    let output = cmd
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
    let has_a_to_b = arr.iter().any(|rule| {
        let ant: Vec<&str> = rule["antecedent"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        let con: Vec<&str> = rule["consequent"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        ant == ["a"] && con == ["b"]
    });
    assert!(has_a_to_b, "expected a->b despite empty/spacey lines");
}
