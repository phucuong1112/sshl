//! Test helper utilities.

use std::path::{Path, PathBuf};

/// Get the path to a test fixture file.
pub fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("integration")
        .join("fixtures")
        .join(name)
}

/// Sample SSH config for testing.
pub const SAMPLE_CONFIG: &str = r#"
# tag: prod, web
Host prod-web-01
  HostName 10.0.1.5
  User deploy
  Port 22
  IdentityFile ~/.ssh/prod_key

# tag: prod, web
Host prod-web-02
  HostName 10.0.1.6
  User deploy

# tag: staging, db
Host staging-db
  HostName 10.0.2.1
  User admin

# tag: dev
Host dev-api
  HostName 10.0.3.2
  User dev

# tag: jump
Host bastion
  HostName bastion.example.com
  User root
"#;
