//! Parse ~/.ssh/config files with Include support.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::ssh::host::SshHost;
use crate::ssh::metadata::{extract_raw_config, extract_tags_from_block};
use crate::utils::error::{Result, SshlError};

/// Parse an SSH config file and return a list of SshHost entries.
pub fn parse_ssh_config(path: &Path) -> Result<Vec<SshHost>> {
    let content = fs::read_to_string(path)
        .map_err(|e| SshlError::ConfigParse(format!("Cannot read {}: {}", path.display(), e)))?;
    parse_ssh_config_str(&content, path.to_string_lossy().as_ref())
}

/// Parse SSH config from a string (for testing).
pub fn parse_ssh_config_str(content: &str, source_file: &str) -> Result<Vec<SshHost>> {
    let lines: Vec<&str> = content.lines().collect();
    let mut hosts: Vec<SshHost> = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let trimmed = lines[i].trim();

        // Handle Include directives
        if trimmed.starts_with("Include ") {
            let include_path = trimmed.trim_start_matches("Include ").trim();
            let expanded = expand_include_path(include_path);
            for inc_path in expanded {
                if inc_path.exists() {
                    match parse_ssh_config(&inc_path) {
                        Ok(mut included_hosts) => hosts.append(&mut included_hosts),
                        Err(e) => {
                            log::warn!(
                                "Failed to parse included config {}: {}",
                                inc_path.display(),
                                e
                            );
                        }
                    }
                }
            }
            i += 1;
            continue;
        }

        // Handle Host entries
        if trimmed.starts_with("Host ") || trimmed.starts_with("Host\t") {
            // Strip inline comments before parsing host names
            let host_part = trimmed.trim_start_matches("Host").trim();
            let host_part = if let Some(idx) = host_part.find('#') {
                host_part[..idx].trim()
            } else {
                host_part
            };
            let host_names = host_part.split_whitespace().collect::<Vec<_>>();

            // Collect context lines for tag extraction (up to 3 lines above)
            let context_start = i.saturating_sub(3);
            let context_lines: Vec<&str> = lines[context_start..=i].to_vec();

            // Extract tags from context and inline
            let tags = extract_tags_from_block(&context_lines);

            // Extract raw config block
            let raw_config = extract_raw_config(&lines, i);

            // Parse host properties
            let mut props = parse_host_properties(&lines, i + 1);

            for host_name in host_names {
                // Skip wildcard entries
                if host_name.contains('*') || host_name.contains('?') {
                    continue;
                }

                let mut host = SshHost::new(host_name.to_string());
                host.hostname = props
                    .remove("hostname")
                    .or_else(|| props.get("hostname").cloned())
                    .unwrap_or_default();
                host.user = props
                    .remove("user")
                    .or_else(|| props.get("user").cloned())
                    .unwrap_or_default();
                host.port = props
                    .remove("port")
                    .or_else(|| props.get("port").cloned())
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(22);
                host.identity_file = props
                    .remove("identityfile")
                    .or_else(|| props.get("identityfile").cloned());
                host.proxy_jump = props
                    .remove("proxyjump")
                    .or_else(|| props.get("proxyjump").cloned());
                host.tags = tags.clone();
                host.raw_config = raw_config.clone();
                host.line_number = i + 1; // 1-indexed
                host.config_file = source_file.to_string();

                // Re-insert consumed props for next host name
                if !host.hostname.is_empty() {
                    props.insert("hostname".to_string(), host.hostname.clone());
                }
                if !host.user.is_empty() {
                    props.insert("user".to_string(), host.user.clone());
                }
                if host.port != 22 {
                    props.insert("port".to_string(), host.port.to_string());
                }
                if let Some(ref id) = host.identity_file {
                    props.insert("identityfile".to_string(), id.clone());
                }
                if let Some(ref pj) = host.proxy_jump {
                    props.insert("proxyjump".to_string(), pj.clone());
                }

                hosts.push(host);
            }
        }

        i += 1;
    }

    Ok(hosts)
}

/// Parse host properties (indented lines after Host).
fn parse_host_properties(lines: &[&str], start: usize) -> HashMap<String, String> {
    let mut props = HashMap::new();

    for line in lines.iter().skip(start) {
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
        if trimmed.starts_with('#') {
            continue;
        }

        // Remove inline comments
        let without_comment = if let Some(idx) = trimmed.find(" #") {
            &trimmed[..idx]
        } else {
            trimmed
        };

        // Parse key-value pairs
        if let Some((key, value)) = parse_config_directive(without_comment) {
            props.insert(key.to_lowercase(), value);
        }
    }

    props
}

/// Parse a single config directive (e.g., "HostName 10.0.1.5").
fn parse_config_directive(line: &str) -> Option<(String, String)> {
    let trimmed = line.trim();

    // Try space separator first
    if let Some(pos) = trimmed.find(char::is_whitespace) {
        let key = trimmed[..pos].trim().to_string();
        let value = trimmed[pos + 1..].trim().to_string();
        if !key.is_empty() && !value.is_empty() {
            return Some((key, value));
        }
    }

    // Try = separator
    if let Some(pos) = trimmed.find('=') {
        let key = trimmed[..pos].trim().to_string();
        let value = trimmed[pos + 1..].trim().to_string();
        if !key.is_empty() && !value.is_empty() {
            return Some((key, value));
        }
    }

    None
}

/// Expand Include paths (handles ~ and globs).
fn expand_include_path(path: &str) -> Vec<PathBuf> {
    let expanded = if path.starts_with('~') {
        if let Some(home) = dirs::home_dir() {
            path.replacen('~', &home.to_string_lossy(), 1)
        } else {
            path.to_string()
        }
    } else {
        path.to_string()
    };

    // Simple glob support
    if expanded.contains('*') {
        if let Ok(entries) = glob_paths(&expanded) {
            return entries;
        }
    }

    vec![PathBuf::from(expanded)]
}

/// Simple glob pattern matching for Include paths.
fn glob_paths(pattern: &str) -> std::result::Result<Vec<PathBuf>, std::io::Error> {
    let parent = Path::new(pattern)
        .parent()
        .unwrap_or_else(|| Path::new("."));
    let file_pattern = Path::new(pattern)
        .file_name()
        .map(|f| f.to_string_lossy().to_string())
        .unwrap_or_default();

    let mut results = Vec::new();

    if parent.exists() {
        for entry in fs::read_dir(parent)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if matches_glob(&name, &file_pattern) {
                results.push(entry.path());
            }
        }
    }

    results.sort();
    Ok(results)
}

/// Simple glob matching (supports * wildcard).
fn matches_glob(name: &str, pattern: &str) -> bool {
    if pattern == "*" {
        return true;
    }

    if let Some(suffix) = pattern.strip_prefix('*') {
        return name.ends_with(suffix);
    }

    if let Some(prefix) = pattern.strip_suffix('*') {
        return name.starts_with(prefix);
    }

    name == pattern
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_basic_config() {
        let config = "Host test\n  HostName 10.0.0.1\n  User admin\n  Port 22";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].name, "test");
        assert_eq!(hosts[0].hostname, "10.0.0.1");
        assert_eq!(hosts[0].user, "admin");
        assert_eq!(hosts[0].port, 22);
    }

    #[test]
    fn test_parse_multiple_hosts() {
        let config = "\
Host web-01
  HostName 10.0.1.1
  User deploy

Host web-02
  HostName 10.0.1.2
  User deploy
";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts.len(), 2);
        assert_eq!(hosts[0].name, "web-01");
        assert_eq!(hosts[1].name, "web-02");
    }

    #[test]
    fn test_parse_with_inline_tags() {
        let config = "Host prod-web # tag: prod, web\n  HostName 10.0.1.5\n  User deploy";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts.len(), 1);
        assert!(hosts[0].tags.contains(&"prod".to_string()));
        assert!(hosts[0].tags.contains(&"web".to_string()));
    }

    #[test]
    fn test_parse_user_reported_tag_format() {
        let config = "# tag: homex\nHost homex-app-2\n  HostName 172.104.51.87\n  User sysadmin\n  IdentityFile ~/.ssh/keys/phucuong1112_ed25519";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].name, "homex-app-2");
        assert_eq!(hosts[0].hostname, "172.104.51.87");
        assert_eq!(hosts[0].user, "sysadmin");
        assert!(
            hosts[0].tags.contains(&"homex".to_string()),
            "Expected tag 'homex', got: {:?}",
            hosts[0].tags
        );
        assert!(
            !hosts[0].raw_config.is_empty(),
            "raw_config should not be empty"
        );
        assert!(hosts[0].raw_config.contains("Host homex-app-2"));
        assert!(hosts[0].raw_config.contains("HostName 172.104.51.87"));
    }

    #[test]
    fn test_parse_with_above_line_tags() {
        let config = "# tag: staging, db\nHost staging-db\n  HostName 10.0.2.1\n  User admin";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts.len(), 1);
        assert!(hosts[0].tags.contains(&"staging".to_string()));
        assert!(hosts[0].tags.contains(&"db".to_string()));
    }

    #[test]
    fn test_parse_with_proxy_jump() {
        let config = "Host internal\n  HostName 10.1.0.5\n  User postgres\n  ProxyJump bastion";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].proxy_jump, Some("bastion".to_string()));
    }

    #[test]
    fn test_parse_with_identity_file() {
        let config = "Host prod\n  HostName 10.0.1.5\n  IdentityFile ~/.ssh/prod_key";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].identity_file, Some("~/.ssh/prod_key".to_string()));
    }

    #[test]
    fn test_parse_skips_wildcards() {
        let config = "Host *\n  ServerAliveInterval 60\n\nHost test\n  HostName 10.0.0.1";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].name, "test");
    }

    #[test]
    fn test_parse_empty_config() {
        let config = "";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert!(hosts.is_empty());
    }

    #[test]
    fn test_parse_comments_only() {
        let config = "# This is a comment\n# Another comment\n";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert!(hosts.is_empty());
    }

    #[test]
    fn test_parse_custom_port() {
        let config = "Host custom\n  HostName 10.0.0.1\n  Port 2222";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts[0].port, 2222);
    }

    #[test]
    fn test_parse_equals_separator() {
        let config = "Host test\n  HostName=10.0.0.1\n  User=admin";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts[0].hostname, "10.0.0.1");
        assert_eq!(hosts[0].user, "admin");
    }

    #[test]
    fn test_parse_weird_spacing() {
        let config = "Host    test   \n    HostName   10.0.0.1   \n    User   admin   ";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].name, "test");
        assert_eq!(hosts[0].hostname, "10.0.0.1");
    }

    #[test]
    fn test_parse_tab_separator() {
        let config = "Host\ttest\n\tHostName\t10.0.0.1";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].hostname, "10.0.0.1");
    }

    #[test]
    fn test_parse_raw_config_included() {
        let config = "Host test\n  HostName 10.0.0.1\n  User admin";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert!(hosts[0].raw_config.contains("Host test"));
        assert!(hosts[0].raw_config.contains("HostName 10.0.0.1"));
    }

    #[test]
    fn test_parse_line_number() {
        let config = "\n\nHost test\n  HostName 10.0.0.1";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts[0].line_number, 3);
    }

    #[test]
    fn test_parse_config_directive() {
        assert_eq!(
            parse_config_directive("HostName 10.0.0.1"),
            Some(("HostName".to_string(), "10.0.0.1".to_string()))
        );
        assert_eq!(
            parse_config_directive("User=admin"),
            Some(("User".to_string(), "admin".to_string()))
        );
    }

    #[test]
    fn test_matches_glob() {
        assert!(matches_glob("test.conf", "*"));
        assert!(matches_glob("test.conf", "*.conf"));
        assert!(matches_glob("test.conf", "test*"));
        assert!(!matches_glob("test.conf", "*.txt"));
    }

    #[test]
    fn test_parse_with_include_file() {
        let dir = tempfile::tempdir().unwrap();
        let main_config = dir.path().join("config");
        let included_config = dir.path().join("extra");

        std::fs::write(
            &included_config,
            "Host included\n  HostName 10.0.0.2\n  User root\n",
        )
        .unwrap();

        std::fs::write(
            &main_config,
            format!(
                "Include {}\n\nHost main\n  HostName 10.0.0.1\n  User admin\n",
                included_config.display()
            ),
        )
        .unwrap();

        let hosts = parse_ssh_config(&main_config).unwrap();
        assert_eq!(hosts.len(), 2);
        let names: Vec<&str> = hosts.iter().map(|h| h.name.as_str()).collect();
        assert!(names.contains(&"included"));
        assert!(names.contains(&"main"));
    }

    #[test]
    fn test_parse_large_config() {
        let mut config = String::new();
        for i in 0..100 {
            config.push_str(&format!(
                "# tag: group{}\nHost host-{:03}\n  HostName 10.0.{}.{}\n  User user{}\n\n",
                i % 5,
                i,
                i / 256,
                i % 256,
                i % 3
            ));
        }
        let hosts = parse_ssh_config_str(&config, "test").unwrap();
        assert_eq!(hosts.len(), 100);
    }

    #[test]
    fn test_parse_multiple_host_aliases() {
        let config = "Host alias1 alias2\n  HostName 10.0.0.1\n  User admin";
        let hosts = parse_ssh_config_str(config, "test").unwrap();
        assert_eq!(hosts.len(), 2);
        assert_eq!(hosts[0].name, "alias1");
        assert_eq!(hosts[1].name, "alias2");
    }
}
