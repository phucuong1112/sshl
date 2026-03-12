//! Gist sync workflow tests (mocked).

use sshl::sync::conflict;

#[test]
fn test_conflict_detection_no_conflict() {
    assert!(!conflict::detect_conflict("same", "same"));
}

#[test]
fn test_conflict_detection_with_conflict() {
    assert!(conflict::detect_conflict("local content", "remote content"));
}

#[test]
fn test_diff_summary() {
    let local = "Host a\n  HostName 10.0.0.1\n";
    let remote = "Host a\n  HostName 10.0.0.2\nHost b\n  HostName 10.0.0.3\n";
    let summary = conflict::diff_summary(local, remote);
    assert!(summary.contains("Local:"));
    assert!(summary.contains("Remote:"));
}

#[test]
fn test_diff_summary_identical() {
    let content = "Host a\n  HostName 10.0.0.1\n";
    let summary = conflict::diff_summary(content, content);
    assert!(summary.contains("+0"));
    assert!(summary.contains("-0"));
}
