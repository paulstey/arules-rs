use assert_cmd::Command;
use predicates::str;

fn sample_data() -> String {
    ["a,b,c", "a,b", "a,c", "b,c", "a,b,c"].join("\n")
}

#[test]
fn cli_outputs_json_with_expected_rule() {
    let mut cmd = Command::cargo_bin("arules").unwrap();
    let assert = cmd
        .arg("--minsup")
        .arg("2")
        .arg("--minconf")
        .arg("0.66")
        .write_stdin(sample_data())
        .assert()
        .success();

    // Parse JSON and validate presence of {"antecedent":["a","b"],"consequent":["c"]}
    let output = String::from_utf8(assert.get_output().stdout.clone()).expect("valid UTF-8");
    let v: serde_json::Value = serde_json::from_str(&output).expect("valid JSON");
    let arr = v.as_array().unwrap();
    let mut found = false;
    for rule in arr {
        let ant: Vec<&str> = rule
            .get("antecedent")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let con: Vec<&str> = rule
            .get("consequent")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        if ant == ["a", "b"] && con == ["c"] {
            found = true;
            // Also check support_count
            assert_eq!(rule.get("support_count").unwrap().as_u64().unwrap(), 2);
            break;
        }
    }
    assert!(found, "expected rule [a,b] -> [c] not found in CLI output");
}

#[test]
fn cli_respects_max_k() {
    let mut cmd = Command::cargo_bin("arules").unwrap();
    let output = cmd
        .arg("--minsup")
        .arg("2")
        .arg("--minconf")
        .arg("0.66")
        .arg("--max-k")
        .arg("2")
        .write_stdin(sample_data())
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let v: serde_json::Value = serde_json::from_slice(&output).expect("valid JSON");
    let arr = v.as_array().unwrap();

    // Ensure pair->single rule is absent when triples are not mined
    let absent = arr.iter().all(|rule| {
        let ant: Vec<&str> = rule
            .get("antecedent")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let con: Vec<&str> = rule
            .get("consequent")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        !(ant == ["a", "b"] && con == ["c"])
    });
    assert!(absent);
}

#[test]
fn cli_runs_example_with_no_arguments() {
    let mut cmd = Command::cargo_bin("arules").unwrap();
    let assert = cmd.assert().success();

    let output = String::from_utf8(assert.get_output().stdout.clone()).expect("valid UTF-8");

    // Check that example mode was triggered
    assert!(output.contains("Running example with sample data"));
    assert!(output.contains("sample_data/market_basket.csv"));
    assert!(output.contains("Command: arules --minsup 3 --minconf 0.6"));
    assert!(output.contains("Example complete!"));

    // Check that JSON output is present and valid
    let lines: Vec<&str> = output.lines().collect();
    let json_start = lines.iter().position(|&line| line == "[").unwrap();
    let json_end = lines.iter().position(|&line| line == "]").unwrap();
    let json_lines: Vec<&str> = lines[json_start..=json_end].to_vec();
    let json_str = json_lines.join("\n");

    let v: serde_json::Value = serde_json::from_str(&json_str).expect("valid JSON");
    let arr = v.as_array().unwrap();

    // Should have some rules from the market basket sample
    assert!(!arr.is_empty(), "Example should produce association rules");

    // Verify at least one rule has the expected structure
    let first_rule = &arr[0];
    assert!(first_rule.get("antecedent").is_some());
    assert!(first_rule.get("consequent").is_some());
    assert!(first_rule.get("support").is_some());
    assert!(first_rule.get("confidence").is_some());
    assert!(first_rule.get("lift").is_some());
    assert!(first_rule.get("support_count").is_some());
}

#[test]
fn cli_requires_minsup_when_using_arguments() {
    let mut cmd = Command::cargo_bin("arules").unwrap();
    cmd.arg("--minconf")
        .arg("0.5")
        .write_stdin(sample_data())
        .assert()
        .failure()
        .stderr(str::contains("--minsup is required when using arguments"));
}

#[test]
fn cli_requires_minconf_when_using_arguments() {
    let mut cmd = Command::cargo_bin("arules").unwrap();
    cmd.arg("--minsup")
        .arg("2")
        .write_stdin(sample_data())
        .assert()
        .failure()
        .stderr(str::contains("--minconf is required when using arguments"));
}

#[test]
fn cli_works_with_file_input() {
    // This test ensures file input still works after our changes
    let mut cmd = Command::cargo_bin("arules").unwrap();
    cmd.arg("--minsup")
        .arg("3")
        .arg("--minconf")
        .arg("0.6")
        .arg("sample_data/market_basket.csv")
        .assert()
        .success();
}
