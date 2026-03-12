//! Merge conflict detection for Gist sync.

/// Compare local and remote content to detect conflicts.
pub fn detect_conflict(local: &str, remote: &str) -> bool {
    local.trim() != remote.trim()
}

/// Generate a simple diff summary between two strings.
pub fn diff_summary(local: &str, remote: &str) -> String {
    let local_lines: Vec<&str> = local.lines().collect();
    let remote_lines: Vec<&str> = remote.lines().collect();

    let mut added = 0;
    let mut removed = 0;

    // Simple line-count based diff
    let local_set: std::collections::HashSet<&str> = local_lines.iter().copied().collect();
    let remote_set: std::collections::HashSet<&str> = remote_lines.iter().copied().collect();

    for line in &remote_set {
        if !local_set.contains(line) {
            added += 1;
        }
    }

    for line in &local_set {
        if !remote_set.contains(line) {
            removed += 1;
        }
    }

    format!(
        "Local: {} lines, Remote: {} lines (+{} -{} changes)",
        local_lines.len(),
        remote_lines.len(),
        added,
        removed
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_conflict() {
        assert!(!detect_conflict("same content", "same content"));
    }

    #[test]
    fn test_conflict_detected() {
        assert!(detect_conflict("local content", "remote content"));
    }

    #[test]
    fn test_whitespace_ignored() {
        assert!(!detect_conflict("content  \n", "content\n"));
    }

    #[test]
    fn test_diff_summary() {
        let local = "Host a\n  HostName 10.0.0.1\n";
        let remote = "Host a\n  HostName 10.0.0.2\nHost b\n  HostName 10.0.0.3\n";
        let summary = diff_summary(local, remote);
        assert!(summary.contains("Local:"));
        assert!(summary.contains("Remote:"));
        assert!(summary.contains("changes"));
    }

    #[test]
    fn test_diff_summary_identical() {
        let content = "Host a\n  HostName 10.0.0.1\n";
        let summary = diff_summary(content, content);
        assert!(summary.contains("+0"));
        assert!(summary.contains("-0"));
    }
}
