//! End-to-end config parsing tests.

use std::path::Path;

use sshl::ssh::config_parser;

fn fixture_path(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("integration")
        .join("fixtures")
        .join(name)
}

const SAMPLE_CONFIG: &str = r#"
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

#[test]
fn test_parse_sample_config_fixture() {
    let path = fixture_path("sample_config");
    let hosts = config_parser::parse_ssh_config(&path).unwrap();
    assert!(
        hosts.len() >= 5,
        "Expected at least 5 hosts, got {}",
        hosts.len()
    );
}

#[test]
fn test_parse_sample_config_str() {
    let hosts = config_parser::parse_ssh_config_str(SAMPLE_CONFIG, "test").unwrap();
    assert_eq!(hosts.len(), 5);

    let names: Vec<&str> = hosts.iter().map(|h| h.name.as_str()).collect();
    assert!(names.contains(&"prod-web-01"));
    assert!(names.contains(&"prod-web-02"));
    assert!(names.contains(&"staging-db"));
    assert!(names.contains(&"dev-api"));
    assert!(names.contains(&"bastion"));
}

#[test]
fn test_parsed_host_details() {
    let hosts = config_parser::parse_ssh_config_str(SAMPLE_CONFIG, "test").unwrap();

    let prod_web = hosts.iter().find(|h| h.name == "prod-web-01").unwrap();
    assert_eq!(prod_web.hostname, "10.0.1.5");
    assert_eq!(prod_web.user, "deploy");
    assert_eq!(prod_web.port, 22);
    assert_eq!(prod_web.identity_file, Some("~/.ssh/prod_key".to_string()));
    assert!(prod_web.tags.contains(&"prod".to_string()));
    assert!(prod_web.tags.contains(&"web".to_string()));
}

#[test]
fn test_parsed_tags_correct() {
    let hosts = config_parser::parse_ssh_config_str(SAMPLE_CONFIG, "test").unwrap();

    let staging_db = hosts.iter().find(|h| h.name == "staging-db").unwrap();
    assert!(staging_db.tags.contains(&"staging".to_string()));
    assert!(staging_db.tags.contains(&"db".to_string()));

    let bastion = hosts.iter().find(|h| h.name == "bastion").unwrap();
    assert!(bastion.tags.contains(&"jump".to_string()));
}

#[test]
fn test_empty_config() {
    let hosts = config_parser::parse_ssh_config_str("", "test").unwrap();
    assert!(hosts.is_empty());
}

#[test]
fn test_config_with_only_comments() {
    let config = "# This is a comment\n# Another comment\n";
    let hosts = config_parser::parse_ssh_config_str(config, "test").unwrap();
    assert!(hosts.is_empty());
}

#[test]
fn test_config_with_wildcards_skipped() {
    let config = "Host *\n  ServerAliveInterval 60\n\nHost real\n  HostName 10.0.0.1\n";
    let hosts = config_parser::parse_ssh_config_str(config, "test").unwrap();
    assert_eq!(hosts.len(), 1);
    assert_eq!(hosts[0].name, "real");
}

#[test]
fn test_full_workflow_with_temp_file() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config");
    std::fs::write(&config_path, SAMPLE_CONFIG).unwrap();

    let hosts = config_parser::parse_ssh_config(&config_path).unwrap();
    assert_eq!(hosts.len(), 5);

    // Verify we can search these hosts
    let results = sshl::search::fuzzy::fuzzy_search(&hosts, "prod");
    assert!(!results.is_empty());
}
