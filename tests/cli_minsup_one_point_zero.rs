use assert_cmd::Command;
use serde_json::Value;

#[test]
fn cli_minsup_one_point_zero_behaves_like_count_one() {
    // Two transactions ensure pairs appear once and become frequent with minsup=1
    let data = [
        "a,b",
        "c,d",
    ].join("\n");

    let mut cmd = Command::cargo_bin("arules").unwrap();
    let output = cmd
        .arg("--minsup").arg("1.0")
        .arg("--minconf").arg("0.5")
        .write_stdin(data)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let v: Value = serde_json::from_slice(&output).expect("valid JSON");
    let arr = v.as_array().unwrap();

    // Expect to see a -> b with confidence 1.0
    let has_a_to_b = arr.iter().any(|rule| {
        let ant: Vec<&str> = rule["antecedent"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        let con: Vec<&str> = rule["consequent"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        ant == ["a"] && con == ["b"]
    });
    assert!(has_a_to_b, "expected a->b when minsup=1.0");
}
