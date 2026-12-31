use assert_cmd::Command;
use asum::config::MIGRATION_GUIDE_URL;
use predicates::prelude::*;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use tempfile::tempdir;

fn init_git_with_staged_file(repo_path: &std::path::Path, filename: &str, content: &str) {
    std::process::Command::new("git")
        .arg("init")
        .current_dir(repo_path)
        .output()
        .unwrap();
    fs::write(repo_path.join(filename), content).unwrap();
    std::process::Command::new("git")
        .args(["add", filename])
        .current_dir(repo_path)
        .output()
        .unwrap();
}

fn spawn_single_response_server(response: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let url = format!("http://{addr}/v1");

    std::thread::spawn(move || {
        if let Ok((mut socket, _)) = listener.accept() {
            let mut buf = [0_u8; 32768];
            let _ = socket.read(&mut buf);
            let _ = socket.write_all(response.as_bytes());
            let _ = socket.shutdown(std::net::Shutdown::Both);
        }
    });

    url
}

#[test]
fn test_help_args() {
    let mut cmd = Command::cargo_bin("asum").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("AI Commit Summarizer"))
        .stdout(predicate::str::contains("-f, --force"))
        .stdout(predicate::str::contains("confirm and run `git commit`"));
}

#[test]
fn test_run_app_unknown_command() {
    let mut cmd = Command::cargo_bin("asum").unwrap();
    cmd.arg("unknown")
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "error: unrecognized subcommand 'unknown'",
        ));
}

#[test]
fn test_run_app_verify_not_found() {
    let dir = tempdir().unwrap();
    let mut cmd = Command::cargo_bin("asum").unwrap();
    cmd.current_dir(dir.path())
        .env("HOME", dir.path())
        .arg("verify")
        .assert()
        .failure()
        .stderr(predicate::str::contains("asum.json"));
}

#[test]
fn test_run_app_verify_legacy_toml_shows_migration_link() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("asum.toml"), "[general]\n").unwrap();

    let mut cmd = Command::cargo_bin("asum").unwrap();
    cmd.current_dir(dir.path())
        .env("HOME", dir.path())
        .arg("verify")
        .assert()
        .failure()
        .stderr(predicate::str::contains("asum.toml"))
        .stderr(predicate::str::contains(MIGRATION_GUIDE_URL));
}

#[test]
fn test_run_app_verify_valid_local_and_global_and_invalid_json() {
    let valid_json = r#"{
        "default_model": "local/llama3",
        "providers": [
            { "slug": "local", "type": "openai", "url": "http://localhost:11434/v1" }
        ]
    }"#;

    // 1. Valid local file
    let local_dir = tempdir().unwrap();
    fs::write(local_dir.path().join("asum.json"), valid_json).unwrap();
    Command::cargo_bin("asum")
        .unwrap()
        .current_dir(local_dir.path())
        .env("HOME", local_dir.path())
        .arg("verify")
        .assert()
        .success()
        .stdout(predicate::str::contains("is valid"));

    // 2. Valid global file
    let home_dir = tempdir().unwrap();
    let global_dir = home_dir.path().join(".asum");
    fs::create_dir_all(&global_dir).unwrap();
    fs::write(global_dir.join("asum.json"), valid_json).unwrap();
    let empty_dir = tempdir().unwrap();
    Command::cargo_bin("asum")
        .unwrap()
        .current_dir(empty_dir.path())
        .env("HOME", home_dir.path())
        .arg("verify")
        .assert()
        .success()
        .stdout(predicate::str::contains("is valid"));

    // 3. Invalid JSON
    let bad_dir = tempdir().unwrap();
    fs::write(bad_dir.path().join("asum.json"), "{ invalid json").unwrap();
    Command::cargo_bin("asum")
        .unwrap()
        .current_dir(bad_dir.path())
        .env("HOME", bad_dir.path())
        .arg("verify")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Failed to parse JSON"));
}

#[test]
fn test_run_app_full_flow_no_staged() {
    let dir = tempdir().unwrap();
    std::process::Command::new("git")
        .arg("init")
        .current_dir(dir.path())
        .output()
        .unwrap();

    fs::write(
        dir.path().join("asum.json"),
        r#"{
            "default_model": "local/llama3",
            "providers": [
                { "slug": "local", "type": "openai", "url": "http://localhost:11434/v1" }
            ]
        }"#,
    )
    .unwrap();

    Command::cargo_bin("asum")
        .unwrap()
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .assert()
        .success();
}

#[test]
fn test_run_app_full_flow_custom_slug_logs_host_and_redacts_key() {
    let dir = tempdir().unwrap();
    init_git_with_staged_file(dir.path(), "test.rs", "fn main() {}");

    let url = spawn_single_response_server(
        "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: application/json\r\n\r\n{\"choices\":[{\"finish_reason\":\"stop\",\"message\":{\"content\":\"feat: custom slug success\"}}]}",
    );

    let secret_key = "sk-cli-super-secret-do-not-log";
    fs::write(
        dir.path().join("asum.json"),
        format!(
            r#"{{
                "default_model": "acme-custom/my-model-1",
                "providers": [
                    {{
                        "slug": "acme-custom",
                        "type": "openai",
                        "url": "{url}",
                        "api_key": "{secret_key}"
                    }}
                ]
            }}"#
        ),
    )
    .unwrap();

    Command::cargo_bin("asum")
        .unwrap()
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("feat: custom slug success"))
        .stderr(predicate::str::contains("acme-custom/my-model-1"))
        .stderr(predicate::str::contains("127.0.0.1"))
        .stderr(predicate::str::contains(secret_key).not());
}

#[test]
fn test_run_app_cross_api_type_fallback_openai_to_claude() {
    let dir = tempdir().unwrap();
    init_git_with_staged_file(dir.path(), "lib.rs", "pub fn hi() {}");

    let primary_url = spawn_single_response_server(
        "HTTP/1.1 500 Internal Server Error\r\nConnection: close\r\nContent-Type: text/plain\r\n\r\nprimary boom",
    );
    let fallback_url = spawn_single_response_server(
        "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: application/json\r\n\r\n{\"stop_reason\":\"end_turn\",\"content\":[{\"type\":\"text\",\"text\":\"fix: claude fallback success\"}]}",
    );

    fs::write(
        dir.path().join("asum.json"),
        format!(
            r#"{{
                "default_model": "primary/gpt-5.4",
                "fallback_models": ["backup/claude-sonnet-4-6"],
                "providers": [
                    {{
                        "slug": "primary",
                        "type": "openai",
                        "url": "{primary_url}",
                        "api_key": "k1"
                    }},
                    {{
                        "slug": "backup",
                        "type": "claude",
                        "url": "{fallback_url}",
                        "api_key": "k2"
                    }}
                ]
            }}"#
        ),
    )
    .unwrap();

    Command::cargo_bin("asum")
        .unwrap()
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("fix: claude fallback success"));
}

#[test]
fn test_run_app_logs_fallback_hosts_and_reports_error_causes_without_url() {
    let dir = tempdir().unwrap();
    init_git_with_staged_file(dir.path(), "lib.rs", "pub fn hi() {}");

    // Port 1 refuses connections, so both providers fail at the transport level
    fs::write(
        dir.path().join("asum.json"),
        r#"{
            "default_model": "primary/m1",
            "fallback_models": ["backup/m2"],
            "providers": [
                { "slug": "primary", "type": "openai", "url": "http://127.0.0.1:1/v1" },
                { "slug": "backup", "type": "openai", "url": "http://user:url-secret@localhost:1/v1" }
            ]
        }"#,
    )
    .unwrap();

    Command::cargo_bin("asum")
        .unwrap()
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("backup/m2' (host: localhost)"))
        .stderr(predicate::str::contains(
            "- primary/m1: primary/m1: HTTP request failed: ",
        ))
        .stderr(predicate::str::contains(
            "- backup/m2: backup/m2: HTTP request failed: ",
        ))
        .stderr(predicate::str::contains("url-secret").not());
}

#[test]
fn test_run_app_with_tree_view_hunk_reduction_and_truncation() {
    let dir = tempdir().unwrap();
    init_git_with_staged_file(
        dir.path(),
        "test.rs",
        "fn main() {\n// line 1\n// line 2\n}",
    );

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let url = format!("http://{addr}/v1");

    std::thread::spawn(move || {
        if let Ok((mut socket, _)) = listener.accept() {
            let mut buf = [0_u8; 32768];
            let n = socket.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            assert!(req.contains("[STAGED FILES TREE]"));
            assert!(req.contains("test.rs (Added)"));
            assert!(req.contains("[INPUT DIFF]"));

            let response = "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: application/json\r\n\r\n{\"choices\":[{\"finish_reason\":\"stop\",\"message\":{\"content\":\"feat: tree and hunk\"}}]}";
            let _ = socket.write_all(response.as_bytes());
            let _ = socket.shutdown(std::net::Shutdown::Both);
        }
    });

    fs::write(
        dir.path().join("asum.json"),
        format!(
            r#"{{
                "default_model": "local/m1",
                "providers": [
                    {{ "slug": "local", "type": "openai", "url": "{url}" }}
                ],
                "diff": {{
                    "max_length": 1000,
                    "tree_view": true,
                    "reduction_mode": "hunk",
                    "max_hunks_per_file": 1
                }}
            }}"#
        ),
    )
    .unwrap();

    Command::cargo_bin("asum")
        .unwrap()
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("feat: tree and hunk"));
}

#[test]
fn test_run_app_summarize_fail() {
    let dir = tempdir().unwrap();
    init_git_with_staged_file(dir.path(), "main.rs", "fn main() {}");

    let url = spawn_single_response_server(
        "HTTP/1.1 500 Internal Server Error\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
    );

    fs::write(
        dir.path().join("asum.json"),
        format!(
            r#"{{
                "default_model": "local/m1",
                "providers": [
                    {{ "slug": "local", "type": "openai", "url": "{url}" }}
                ]
            }}"#
        ),
    )
    .unwrap();

    Command::cargo_bin("asum")
        .unwrap()
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .assert()
        .failure();
}
