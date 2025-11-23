use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_help_flag() {
    let mut cmd = Command::cargo_bin("csv-to-jsonl").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("converts CSV files to JSONL"));
}

#[test]
fn test_version_flag() {
    let mut cmd = Command::cargo_bin("csv-to-jsonl").unwrap();
    cmd.arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("csv-to-jsonl"));
}

#[test]
fn test_missing_arguments() {
    let mut cmd = Command::cargo_bin("csv-to-jsonl").unwrap();
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("required arguments"));
}

#[test]
fn test_basic_conversion() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("input.csv");
    let output_path = temp_dir.path().join("output.jsonl");

    // Create test CSV
    fs::write(&input_path, "name,age\nAlice,30\nBob,25").unwrap();

    // Run conversion
    let mut cmd = Command::cargo_bin("csv-to-jsonl").unwrap();
    cmd.arg(&input_path)
        .arg(&output_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("Successfully converted"));

    // Verify output exists
    assert!(output_path.exists());

    // Verify output contains expected data
    let output = fs::read_to_string(&output_path).unwrap();
    assert!(output.contains("Alice"));
    assert!(output.contains("Bob"));
    assert!(output.contains("\"age\":"));
    assert!(output.contains("\"name\":"));
}

#[test]
fn test_type_inference() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("input.csv");
    let output_path = temp_dir.path().join("output.jsonl");

    fs::write(&input_path, "name,age,active\nAlice,30,true").unwrap();

    let mut cmd = Command::cargo_bin("csv-to-jsonl").unwrap();
    cmd.arg("--type-inference")
        .arg(&input_path)
        .arg(&output_path)
        .assert()
        .success();

    let output = fs::read_to_string(&output_path).unwrap();
    // Should have number without quotes
    assert!(output.contains("\"age\":30"));
    // Should have boolean without quotes
    assert!(output.contains("\"active\":true"));
}

#[test]
fn test_retain_order() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("input.csv");
    let output_path = temp_dir.path().join("output.jsonl");

    fs::write(&input_path, "name,age,city\nAlice,30,NYC").unwrap();

    let mut cmd = Command::cargo_bin("csv-to-jsonl").unwrap();
    cmd.arg("--retain-order")
        .arg(&input_path)
        .arg(&output_path)
        .assert()
        .success();

    let output = fs::read_to_string(&output_path).unwrap();
    // Verify field order matches CSV header order
    let name_pos = output.find("\"name\"").unwrap();
    let age_pos = output.find("\"age\"").unwrap();
    let city_pos = output.find("\"city\"").unwrap();
    assert!(name_pos < age_pos && age_pos < city_pos);
}

#[test]
fn test_skip_empty() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("input.csv");
    let output_path = temp_dir.path().join("output.jsonl");

    fs::write(&input_path, "name,age\nAlice,30\n,\nBob,25").unwrap();

    let mut cmd = Command::cargo_bin("csv-to-jsonl").unwrap();
    cmd.arg("--skip-empty")
        .arg(&input_path)
        .arg(&output_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("2 records")); // Should skip empty row

    let output = fs::read_to_string(&output_path).unwrap();
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 2); // Only 2 records, empty row skipped
}

#[test]
fn test_delimiter_tab() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("input.tsv");
    let output_path = temp_dir.path().join("output.jsonl");

    fs::write(&input_path, "name\tage\nAlice\t30").unwrap();

    let mut cmd = Command::cargo_bin("csv-to-jsonl").unwrap();
    cmd.arg("--delimiter")
        .arg("tab")
        .arg(&input_path)
        .arg(&output_path)
        .assert()
        .success();

    let output = fs::read_to_string(&output_path).unwrap();
    assert!(output.contains("Alice"));
    assert!(output.contains("30"));
}

#[test]
fn test_no_headers() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("input.csv");
    let output_path = temp_dir.path().join("output.jsonl");

    fs::write(&input_path, "Alice,30\nBob,25").unwrap();

    let mut cmd = Command::cargo_bin("csv-to-jsonl").unwrap();
    cmd.arg("--no-headers")
        .arg(&input_path)
        .arg(&output_path)
        .assert()
        .success();

    let output = fs::read_to_string(&output_path).unwrap();
    assert!(output.contains("\"field_0\""));
    assert!(output.contains("\"field_1\""));
}

#[test]
fn test_unwrap_json() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("input.csv");
    let output_path = temp_dir.path().join("output.jsonl");

    fs::write(
        &input_path,
        "name,data\nAlice,\"{\"\"key\"\":\"\"value\"\"}\"",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("csv-to-jsonl").unwrap();
    cmd.arg("--unwrap")
        .arg(&input_path)
        .arg(&output_path)
        .assert()
        .success();

    let output = fs::read_to_string(&output_path).unwrap();
    // Should have nested object, not escaped string
    assert!(output.contains("\"data\":{"));
    assert!(output.contains("\"key\":\"value\""));
}

#[test]
fn test_file_not_found() {
    let temp_dir = TempDir::new().unwrap();
    let output_path = temp_dir.path().join("output.jsonl");

    let mut cmd = Command::cargo_bin("csv-to-jsonl").unwrap();
    cmd.arg("nonexistent.csv")
        .arg(&output_path)
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error"));
}
