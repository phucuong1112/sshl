//! Yank menu helper (rendered via help_bar in Pending mode).

use crate::ssh::host::SshHost;

/// Get the yank content based on the selected action.
pub enum YankContent {
    Hostname(String),
    Command(String),
    ForwardString(String),
}

/// Build the yank content for a host.
pub fn build_yank_content(host: &SshHost, action: YankAction) -> String {
    match action {
        YankAction::Hostname => host.name.clone(),
        YankAction::Host => {
            if host.hostname.is_empty() {
                host.name.clone()
            } else {
                host.hostname.clone()
            }
        }
        YankAction::Command => format!("ssh {}", host.name),
        YankAction::Forward => {
            format!(
                "ssh -L LOCAL_PORT:127.0.0.1:REMOTE_PORT {} -N -f",
                host.name
            )
        }
        YankAction::Raw => host.raw_config.clone(),
    }
}

/// Yank action types.
#[derive(Debug, Clone, PartialEq)]
pub enum YankAction {
    Hostname,
    Host,
    Command,
    Forward,
    Raw,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_yank_hostname() {
        let mut host = SshHost::new("test".to_string());
        host.hostname = "10.0.0.1".to_string();
        let content = build_yank_content(&host, YankAction::Hostname);
        assert_eq!(content, "test");
    }

    #[test]
    fn test_yank_hostname_fallback() {
        let host = SshHost::new("test".to_string());
        let content = build_yank_content(&host, YankAction::Hostname);
        assert_eq!(content, "test");
    }

    #[test]
    fn test_yank_host() {
        let mut host = SshHost::new("test".to_string());
        host.hostname = "10.0.0.1".to_string();
        let content = build_yank_content(&host, YankAction::Host);
        assert_eq!(content, "10.0.0.1");
    }

    #[test]
    fn test_yank_command() {
        let host = SshHost::new("prod-web".to_string());
        let content = build_yank_content(&host, YankAction::Command);
        assert_eq!(content, "ssh prod-web");
    }

    #[test]
    fn test_yank_forward() {
        let mut host = SshHost::new("prod-web".to_string());
        host.hostname = "10.0.1.5".to_string();
        let content = build_yank_content(&host, YankAction::Forward);
        assert!(content.contains("ssh -L"));
        assert!(content.contains("127.0.0.1"));
        assert!(content.contains("prod-web"));
        assert!(content.contains("-N"));
        assert!(content.contains("-f"));
    }

    #[test]
    fn test_yank_raw() {
        let mut host = SshHost::new("prod-web".to_string());
        host.raw_config = "Host prod-web\n  HostName 10.0.1.5\n  User deploy".to_string();
        let content = build_yank_content(&host, YankAction::Raw);
        assert_eq!(content, "Host prod-web\n  HostName 10.0.1.5\n  User deploy");
    }
}
