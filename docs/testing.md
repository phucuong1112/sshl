# Testing Strategy

## Overview

sshl uses a multi-layered testing approach with unit tests, integration tests, and benchmarks.

## Running Tests

```bash
# All tests
cargo test --all-features

# Specific module
cargo test ssh::config_parser::tests
cargo test storage::history::tests
cargo test search::fuzzy::tests

# Integration tests only
cargo test --test config_parsing
cargo test --test tui_navigation
cargo test --test gist_sync

# With output
cargo test -- --nocapture

# Benchmarks
cargo bench
```

## Test Organization

### Unit Tests
Every module with logic has a `#[cfg(test)] mod tests` block:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature() {
        // ...
    }
}
```

### Integration Tests
Located in `tests/integration/`:
- `config_parsing.rs` — End-to-end SSH config parsing
- `tui_navigation.rs` — State machine transitions
- `gist_sync.rs` — Sync conflict detection

### Test Fixtures
Located in `tests/integration/fixtures/`:
- `sample_config` — Standard SSH config with tags
- `sample_config_with_includes` — Config with Include directives

## Mock Strategy

| Component | Mock Approach |
|-----------|---------------|
| File system | `tempfile` crate |
| Database | In-memory SQLite (`:memory:`) |
| Network | `mockito` for HTTP, localhost for TCP |
| Clipboard | Skip in CI (platform-dependent) |
| Terminal | Test state logic, not rendering |

## Coverage Goals

| Module | Target |
|--------|--------|
| Config parser | 95%+ |
| State machine | 95%+ |
| Search/filter | 95%+ |
| Database ops | 90%+ |
| Theme system | 85%+ |
| Overall | 85%+ |

## Writing New Tests

1. **Unit test**: Add to the `#[cfg(test)]` module in the same file
2. **Integration test**: Add to `tests/integration/`
3. **Benchmark**: Add to `benches/`

### Test Naming Convention
```rust
#[test]
fn test_<function_name>_<scenario>() { ... }

// Examples:
fn test_parse_basic_config() { ... }
fn test_fuzzy_search_empty_query() { ... }
fn test_record_connection_increments_count() { ... }
```

### Async Tests
Use `#[tokio::test]` for async tests:
```rust
#[tokio::test]
async fn test_check_host_timeout() {
    let result = check_host("test", "192.0.2.1", 22, 1).await;
    assert_eq!(result.status, HealthStatus::Offline);
}
```
