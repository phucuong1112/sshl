//! SSH command construction using the Builder pattern.

use crate::ssh::host::SshHost;

/// Builder for constructing SSH commands.
#[derive(Debug, Clone)]
#[allow(clippy::too_many_arguments)]
pub struct SshCommandBuilder {
    host: String,
    #[allow(dead_code)]
    hostname: Option<String>,
    user: Option<String>,
    port: Option<u16>,
    identity_file: Option<String>,
    proxy_jump: Option<String>,
    local_forward: Option<PortForward>,
    no_terminal: bool,
    extra_args: Vec<String>,
}

/// Represents a local port forwarding configuration.
#[derive(Debug, Clone)]
pub struct PortForward {
    pub local_port: u16,
    pub remote_host: String,
    pub remote_port: u16,
}

impl PortForward {
    pub fn new(local_port: u16, remote_host: String, remote_port: u16) -> Self {
        Self {
            local_port,
            remote_host,
            remote_port,
        }
    }

    /// Returns the -L argument string.
    pub fn to_arg(&self) -> String {
        format!(
            "{}:{}:{}",
            self.local_port, self.remote_host, self.remote_port
        )
    }
}

impl SshCommandBuilder {
    /// Create a new builder from a host alias.
    pub fn new(host: &str) -> Self {
        Self {
            host: host.to_string(),
            hostname: None,
            user: None,
            port: None,
            identity_file: None,
            proxy_jump: None,
            local_forward: None,
            no_terminal: false,
            extra_args: Vec::new(),
        }
    }

    /// Create a builder from an SshHost struct.
    pub fn from_host(host: &SshHost) -> Self {
        Self {
            host: host.name.clone(),
            hostname: if host.hostname.is_empty() {
                None
            } else {
                Some(host.hostname.clone())
            },
            user: if host.user.is_empty() {
                None
            } else {
                Some(host.user.clone())
            },
            port: if host.port != 22 {
                Some(host.port)
            } else {
                None
            },
            identity_file: host.identity_file.clone(),
            proxy_jump: host.proxy_jump.clone(),
            local_forward: None,
            no_terminal: false,
            extra_args: Vec::new(),
        }
    }

    pub fn user(mut self, user: &str) -> Self {
        self.user = Some(user.to_string());
        self
    }

    pub fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    pub fn identity_file(mut self, path: &str) -> Self {
        self.identity_file = Some(path.to_string());
        self
    }

    pub fn proxy_jump(mut self, jump: &str) -> Self {
        self.proxy_jump = Some(jump.to_string());
        self
    }

    pub fn local_forward(mut self, forward: PortForward) -> Self {
        self.local_forward = Some(forward);
        self.no_terminal = true;
        self
    }

    pub fn no_terminal(mut self, no_term: bool) -> Self {
        self.no_terminal = no_term;
        self
    }

    pub fn extra_arg(mut self, arg: &str) -> Self {
        self.extra_args.push(arg.to_string());
        self
    }

    /// Build the SSH command as a vector of arguments.
    pub fn build(&self) -> Vec<String> {
        let mut args = vec!["ssh".to_string()];

        if let Some(ref user) = self.user {
            args.push("-l".to_string());
            args.push(user.clone());
        }

        if let Some(port) = self.port {
            args.push("-p".to_string());
            args.push(port.to_string());
        }

        if let Some(ref identity) = self.identity_file {
            args.push("-i".to_string());
            args.push(identity.clone());
        }

        if let Some(ref proxy) = self.proxy_jump {
            args.push("-J".to_string());
            args.push(proxy.clone());
        }

        if let Some(ref forward) = self.local_forward {
            args.push("-L".to_string());
            args.push(forward.to_arg());
        }

        if self.no_terminal {
            args.push("-N".to_string());
        }

        for arg in &self.extra_args {
            args.push(arg.clone());
        }

        args.push(self.host.clone());
        args
    }

    /// Build as a single command string.
    pub fn build_string(&self) -> String {
        self.build().join(" ")
    }

    /// Build the port forwarding string for clipboard.
    pub fn forward_string(&self) -> Option<String> {
        self.local_forward.as_ref().map(|f| {
            format!(
                "ssh -L {}:{}:{} {} -N",
                f.local_port, f.remote_host, f.remote_port, self.host
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_command() {
        let cmd = SshCommandBuilder::new("prod-web").build_string();
        assert_eq!(cmd, "ssh prod-web");
    }

    #[test]
    fn test_command_with_user() {
        let cmd = SshCommandBuilder::new("prod-web")
            .user("deploy")
            .build_string();
        assert_eq!(cmd, "ssh -l deploy prod-web");
    }

    #[test]
    fn test_command_with_port() {
        let cmd = SshCommandBuilder::new("prod-web").port(2222).build_string();
        assert_eq!(cmd, "ssh -p 2222 prod-web");
    }

    #[test]
    fn test_command_with_identity() {
        let cmd = SshCommandBuilder::new("prod-web")
            .identity_file("~/.ssh/prod")
            .build_string();
        assert_eq!(cmd, "ssh -i ~/.ssh/prod prod-web");
    }

    #[test]
    fn test_command_with_proxy() {
        let cmd = SshCommandBuilder::new("internal")
            .proxy_jump("bastion")
            .build_string();
        assert_eq!(cmd, "ssh -J bastion internal");
    }

    #[test]
    fn test_command_with_port_forward() {
        let fwd = PortForward::new(8080, "localhost".to_string(), 3000);
        let cmd = SshCommandBuilder::new("prod-web")
            .local_forward(fwd)
            .build_string();
        assert_eq!(cmd, "ssh -L 8080:localhost:3000 -N prod-web");
    }

    #[test]
    fn test_command_full() {
        let cmd = SshCommandBuilder::new("prod-web")
            .user("deploy")
            .port(2222)
            .identity_file("~/.ssh/prod")
            .proxy_jump("bastion")
            .build_string();
        assert!(cmd.contains("-l deploy"));
        assert!(cmd.contains("-p 2222"));
        assert!(cmd.contains("-i ~/.ssh/prod"));
        assert!(cmd.contains("-J bastion"));
        assert!(cmd.ends_with("prod-web"));
    }

    #[test]
    fn test_from_host() {
        let mut host = SshHost::new("test".to_string());
        host.hostname = "10.0.0.1".to_string();
        host.user = "admin".to_string();
        host.port = 2222;
        host.proxy_jump = Some("jump".to_string());

        let cmd = SshCommandBuilder::from_host(&host).build_string();
        assert!(cmd.contains("-l admin"));
        assert!(cmd.contains("-p 2222"));
        assert!(cmd.contains("-J jump"));
    }

    #[test]
    fn test_port_forward_to_arg() {
        let fwd = PortForward::new(8080, "localhost".to_string(), 3000);
        assert_eq!(fwd.to_arg(), "8080:localhost:3000");
    }

    #[test]
    fn test_forward_string() {
        let fwd = PortForward::new(8080, "localhost".to_string(), 3000);
        let builder = SshCommandBuilder::new("prod-web").local_forward(fwd);
        assert_eq!(
            builder.forward_string().unwrap(),
            "ssh -L 8080:localhost:3000 prod-web -N"
        );
    }

    #[test]
    fn test_extra_args() {
        let cmd = SshCommandBuilder::new("test")
            .extra_arg("-v")
            .extra_arg("-o StrictHostKeyChecking=no")
            .build_string();
        assert!(cmd.contains("-v"));
        assert!(cmd.contains("-o StrictHostKeyChecking=no"));
    }
}
