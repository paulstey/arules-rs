use assert_cmd::Command;
use serde_json::Value;

fn sample_data() -> String {
    ["a,b,c", "a,b", "a,c", "b,c", "a,b,c"].join("\n")
}

#[test]
fn cli_supports_fractional_minsup() {
    let mut cmd = Command::cargo_bin("arules").unwrap();
    let output = cmd
        .arg("--minsup")
        .arg("0.6") // ceil(0.6 * 5) = 3
        .arg("--minconf")
        .arg("0.5")
        .write_stdin(sample_data())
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
    assert!(has_a_to_b, "expected single->single rule present with minsup fraction");

    let has_ab_to_c = arr.iter().any(|rule| {
        let ant: Vec<&str> = rule["antecedent"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        let con: Vec<&str> = rule["consequent"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        ant == ["a", "b"] && con == ["c"]
    });
    assert!(!has_ab_to_c, "pair->single rule should be absent without frequent triple");
}
