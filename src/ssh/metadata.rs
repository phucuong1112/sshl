//! Tag extraction from SSH config comments.

use regex::Regex;

lazy_static::lazy_static! {
    /// Regex to match tag comments: `# tag: prod, web` or `# tag: prod`
    static ref TAG_REGEX: Regex = Regex::new(r"#\s*tag:\s*(.+)").unwrap();
}

/// Extracts tags from a comment line.
///
/// Supports:
/// - `# tag: prod, web, critical`
/// - `# tag: prod`
/// - `Host example # tag: prod, web`
pub fn extract_tags(line: &str) -> Vec<String> {
    if let Some(caps) = TAG_REGEX.captures(line) {
        if let Some(tags_str) = caps.get(1) {
            return tags_str
                .as_str()
                .split(',')
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .collect();
        }
    }
    Vec::new()
}

/// Extracts tags from lines above and on the Host line.
///
/// Given a block of lines around a Host entry, returns all found tags.
pub fn extract_tags_from_block(lines: &[&str]) -> Vec<String> {
    let mut tags = Vec::new();
    for line in lines {
        let mut found = extract_tags(line);
        tags.append(&mut found);
    }
    tags.sort();
    tags.dedup();
    tags
}

/// Extracts the raw config text for a host block.
pub fn extract_raw_config(lines: &[&str], start: usize) -> String {
    let mut result = Vec::new();
    // Include the Host line
    if start < lines.len() {
        result.push(lines[start].to_string());
    }
    // Include subsequent indented lines (config directives)
    for line in lines.iter().skip(start + 1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if trimmed.starts_with("Host ") || trimmed.starts_with("Host\t") {
            break;
        }
        if trimmed.starts_with("Match ") {
            break;
        }
        result.push(line.to_string());
    }
    result.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_tags_basic() {
        let tags = extract_tags("# tag: prod, web");
        assert_eq!(tags, vec!["prod", "web"]);
    }

    #[test]
    fn test_extract_tags_single() {
        let tags = extract_tags("# tag: production");
        assert_eq!(tags, vec!["production"]);
    }

    #[test]
    fn test_extract_tags_inline() {
        let tags = extract_tags("Host prod-web # tag: prod, web, critical");
        assert_eq!(tags, vec!["prod", "web", "critical"]);
    }

    #[test]
    fn test_extract_tags_no_tags() {
        let tags = extract_tags("Host prod-web");
        assert!(tags.is_empty());
    }

    #[test]
    fn test_extract_tags_empty_comment() {
        let tags = extract_tags("# this is just a comment");
        assert!(tags.is_empty());
    }

    #[test]
    fn test_extract_tags_with_spaces() {
        let tags = extract_tags("# tag:   prod ,  web ,  critical  ");
        assert_eq!(tags, vec!["prod", "web", "critical"]);
    }

    #[test]
    fn test_extract_tags_from_block_basic() {
        let lines = vec![
            "# tag: prod, web",
            "Host prod-web-01",
            "  HostName 10.0.1.5",
        ];
        let tags = extract_tags_from_block(&lines);
        assert_eq!(tags, vec!["prod", "web"]);
    }

    #[test]
    fn test_extract_tags_from_block_multiple() {
        let lines = vec!["# tag: prod", "# tag: web, critical", "Host prod-web-01"];
        let tags = extract_tags_from_block(&lines);
        assert_eq!(tags, vec!["critical", "prod", "web"]);
    }

    #[test]
    fn test_extract_tags_from_block_inline() {
        let lines = vec!["Host prod-web-01 # tag: prod, web", "  HostName 10.0.1.5"];
        let tags = extract_tags_from_block(&lines);
        assert_eq!(tags, vec!["prod", "web"]);
    }

    #[test]
    fn test_extract_tags_dedup() {
        let lines = vec!["# tag: prod, web", "Host prod-web-01 # tag: prod"];
        let tags = extract_tags_from_block(&lines);
        assert_eq!(tags, vec!["prod", "web"]);
    }

    #[test]
    fn test_extract_raw_config() {
        let lines = vec![
            "Host prod-web-01",
            "  HostName 10.0.1.5",
            "  User deploy",
            "  Port 22",
            "",
            "Host another",
        ];
        let raw = extract_raw_config(&lines, 0);
        assert!(raw.contains("Host prod-web-01"));
        assert!(raw.contains("HostName 10.0.1.5"));
        assert!(raw.contains("User deploy"));
        assert!(raw.contains("Port 22"));
        assert!(!raw.contains("Host another"));
    }

    #[test]
    fn test_extract_raw_config_stops_at_next_host() {
        let lines = vec![
            "Host first",
            "  HostName 1.1.1.1",
            "Host second",
            "  HostName 2.2.2.2",
        ];
        let raw = extract_raw_config(&lines, 0);
        assert!(raw.contains("Host first"));
        assert!(raw.contains("HostName 1.1.1.1"));
        assert!(!raw.contains("Host second"));
    }
}
