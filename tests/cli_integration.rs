use assert_cmd::Command;
use predicates::prelude::*;
use std::io::Write;
use tempfile::NamedTempFile;

const SAMPLE_KDL: &str = r#"
// Sample KDL document for testing
config {
    name "my-app"
    version "1.0.0"

    database {
        host "localhost"
        port 5432
        name "app_db"
        ssl true
    }

    server {
        host "0.0.0.0"
        port 8080
        workers 4
    }

    features {
        feature "auth" enabled=true
        feature "logging" enabled=true
        feature "metrics" enabled=false
    }
}

environment "development" {
    debug true
    log_level "debug"
}

environment "production" {
    debug false
    log_level "info"
}

users {
    user "alice" {
        role "admin"
        email "alice@example.com"
    }

    user "bob" {
        role "user"
        email "bob@example.com"
    }
}

// Additional nodes for testing
node1 "value1" prop="test"
node2 42 enabled=true
node3 {
    child "nested"
}
"#;

#[test]
fn test_cli_basic_node_query() {
    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", SAMPLE_KDL).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg(".config")
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("config"));
}

#[test]
fn test_cli_property_query() {
    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", SAMPLE_KDL).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg(".config.name")
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("my-app"));
}

#[test]
fn test_cli_all_nodes_query() {
    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", SAMPLE_KDL).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg(".*")
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("config"))
        .stdout(predicate::str::contains("environment"))
        .stdout(predicate::str::contains("users"));
}

#[test]
fn test_cli_json_output() {
    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", SAMPLE_KDL).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg("--output")
        .arg("json")
        .arg(".config.name")
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("["))
        .stdout(predicate::str::contains("my-app"));
}

#[test]
fn test_cli_yaml_output() {
    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", SAMPLE_KDL).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg("--output")
        .arg("yaml")
        .arg(".config.name")
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("my-app"));
}

#[test]
fn test_cli_text_output() {
    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", SAMPLE_KDL).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg("--output")
        .arg("text")
        .arg(".config.name")
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("my-app"));
}

#[test]
fn test_cli_pretty_output() {
    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", SAMPLE_KDL).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg("--output")
        .arg("pretty")
        .arg(".config")
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Found"))
        .stdout(predicate::str::contains("config"));
}

#[test]
fn test_cli_stdin_input() {
    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg(".config")
        .write_stdin(SAMPLE_KDL)
        .assert()
        .success()
        .stdout(predicate::str::contains("config"));
}

#[test]
fn test_cli_filter_query() {
    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", SAMPLE_KDL).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg(r#".feature[enabled=true]"#)
        .arg(file.path())
        .assert()
        .success();
}

#[test]
fn test_cli_array_index_query() {
    let kdl_with_arrays = r#"
        node "arg0" "arg1" "arg2"
        other "single"
    "#;

    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", kdl_with_arrays).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg(".node[1]")
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("arg1"));
}

#[test]
fn test_cli_named_argument_query() {
    let kdl_with_named_args = r#"
        node "value" key="named_value"
    "#;

    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", kdl_with_named_args).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg(r#".node["key"]"#)
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("named_value"));
}

#[test]
fn test_cli_nonexistent_file_error() {
    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg(".config")
        .arg("/nonexistent/file.kdl")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Failed to read file"));
}

#[test]
fn test_cli_invalid_kdl_error() {
    let invalid_kdl = "invalid {{{ kdl syntax";
    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", invalid_kdl).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg(".config")
        .arg(file.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("Failed to parse KDL"));
}

#[test]
fn test_cli_invalid_query_error() {
    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", SAMPLE_KDL).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg("invalid_query")
        .arg(file.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("must start with"));
}

#[test]
fn test_cli_empty_query_error() {
    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", SAMPLE_KDL).unwrap();

    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg("")
        .arg(file.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("cannot be empty"));
}

#[test]
fn test_cli_help() {
    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "command-line tool for querying KDL",
        ))
        .stdout(predicate::str::contains("EXAMPLES"));
}

#[test]
fn test_cli_version() {
    let mut cmd = Command::cargo_bin("kq").unwrap();
    cmd.arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("0.1.0"));
}
