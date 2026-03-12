//! SSH host data structure.

use serde::{Deserialize, Serialize};

/// Represents a parsed SSH host entry from ~/.ssh/config.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SshHost {
    /// The Host alias name (e.g., "prod-web-01")
    pub name: String,
    /// The actual hostname or IP address
    pub hostname: String,
    /// The SSH user
    pub user: String,
    /// The SSH port (default 22)
    pub port: u16,
    /// Path to the identity file
    pub identity_file: Option<String>,
    /// ProxyJump host
    pub proxy_jump: Option<String>,
    /// Tags extracted from comments
    pub tags: Vec<String>,
    /// Raw config text for preview pane
    pub raw_config: String,
    /// Line number in the config file where this host is defined
    pub line_number: usize,
    /// The config file path this host was parsed from
    pub config_file: String,
}

impl SshHost {
    /// Creates a new SshHost with defaults.
    pub fn new(name: String) -> Self {
        Self {
            name,
            hostname: String::new(),
            user: String::new(),
            port: 22,
            identity_file: None,
            proxy_jump: None,
            tags: Vec::new(),
            raw_config: String::new(),
            line_number: 0,
            config_file: String::new(),
        }
    }

    /// Returns the display name, truncated if needed.
    pub fn display_name(&self, max_len: usize) -> String {
        if self.name.len() > max_len && max_len > 3 {
            format!("{}...", &self.name[..max_len - 3])
        } else {
            self.name.clone()
        }
    }

    /// Returns the SSH command string for this host.
    pub fn ssh_command(&self) -> String {
        format!("ssh {}", self.name)
    }

    /// Returns the full SSH command with explicit options.
    pub fn full_ssh_command(&self) -> String {
        let mut parts = vec!["ssh".to_string()];

        if !self.user.is_empty() {
            parts.push(format!("-l {}", self.user));
        }

        if self.port != 22 {
            parts.push(format!("-p {}", self.port));
        }

        if let Some(ref identity) = self.identity_file {
            parts.push(format!("-i {}", identity));
        }

        if let Some(ref proxy) = self.proxy_jump {
            parts.push(format!("-J {}", proxy));
        }

        if !self.hostname.is_empty() {
            parts.push(self.hostname.clone());
        } else {
            parts.push(self.name.clone());
        }

        parts.join(" ")
    }
}

impl Default for SshHost {
    fn default() -> Self {
        Self::new(String::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_host() {
        let host = SshHost::new("test-host".to_string());
        assert_eq!(host.name, "test-host");
        assert_eq!(host.port, 22);
        assert!(host.tags.is_empty());
        assert!(host.identity_file.is_none());
        assert!(host.proxy_jump.is_none());
    }

    #[test]
    fn test_display_name_short() {
        let host = SshHost::new("short".to_string());
        assert_eq!(host.display_name(15), "short");
    }

    #[test]
    fn test_display_name_truncated() {
        let host = SshHost::new("very-long-hostname-that-should-be-truncated".to_string());
        assert_eq!(host.display_name(15), "very-long-ho...");
    }

    #[test]
    fn test_ssh_command() {
        let host = SshHost::new("prod-web".to_string());
        assert_eq!(host.ssh_command(), "ssh prod-web");
    }

    #[test]
    fn test_full_ssh_command() {
        let mut host = SshHost::new("prod-web".to_string());
        host.hostname = "10.0.1.5".to_string();
        host.user = "deploy".to_string();
        host.port = 2222;
        host.identity_file = Some("~/.ssh/prod".to_string());
        host.proxy_jump = Some("bastion".to_string());

        let cmd = host.full_ssh_command();
        assert!(cmd.contains("ssh"));
        assert!(cmd.contains("-l deploy"));
        assert!(cmd.contains("-p 2222"));
        assert!(cmd.contains("-i ~/.ssh/prod"));
        assert!(cmd.contains("-J bastion"));
        assert!(cmd.contains("10.0.1.5"));
    }

    #[test]
    fn test_full_ssh_command_minimal() {
        let mut host = SshHost::new("simple".to_string());
        host.hostname = "example.com".to_string();
        let cmd = host.full_ssh_command();
        assert_eq!(cmd, "ssh example.com");
    }

    #[test]
    fn test_default() {
        let host = SshHost::default();
        assert!(host.name.is_empty());
        assert_eq!(host.port, 22);
    }
}
