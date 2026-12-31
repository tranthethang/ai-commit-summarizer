//! Tests for `bin/next-version.sh`, which computes the release version.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?} failed: {output:?}");
}

fn run(tags: &[&str], args: &[&str]) -> Output {
    let repo = TempDir::new().unwrap();
    git(repo.path(), &["init", "-q"]);
    git(
        repo.path(),
        &["commit", "-q", "--allow-empty", "-m", "init"],
    );
    for tag in tags {
        git(repo.path(), &["tag", tag]);
    }
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("bin/next-version.sh");
    Command::new("bash")
        .arg(script)
        .args(args)
        .current_dir(repo.path())
        .output()
        .unwrap()
}

fn assert_version(tags: &[&str], args: &[&str], expected: &str) {
    let output = run(tags, args);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), expected);
}

fn assert_refused(tags: &[&str], args: &[&str], message: &str) {
    let output = run(tags, args);
    assert!(!output.status.success(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(message), "{stderr}");
}

#[test]
fn test_first_release_starts_at_zero_and_ignores_latest_tag() {
    assert_version(&["latest"], &["--month", "12"], "0.12.0");
}

#[test]
fn test_same_month_raises_release_count_numerically() {
    let tags = ["v0.12.0", "v0.12.9", "v0.12.10", "v0.9.30"];
    assert_version(&tags, &["--month", "12"], "0.12.11");
}

#[test]
fn test_later_month_resets_release_count() {
    assert_version(&["v0.8.4"], &["--month", "09"], "0.9.0");
}

#[test]
fn test_major_raises_x_and_allows_january_after_december() {
    assert_version(&["v0.12.3"], &["--major", "--month", "1"], "1.1.0");
}

#[test]
fn test_january_after_december_is_refused_without_major() {
    assert_refused(&["v0.12.3"], &["--month", "1"], "use --major");
}

#[test]
fn test_release_count_above_99_is_refused() {
    assert_refused(&["v0.12.99"], &["--month", "12"], "Z would pass 99");
}

#[test]
fn test_malformed_version_tag_is_refused() {
    assert_refused(&["v0.12"], &["--month", "12"], "does not match vX.M.Z");
}
