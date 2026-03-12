# Contributing Guide

## Development Setup

### Prerequisites
- Rust stable (1.75+): https://rustup.rs/
- SQLite3 development headers (bundled via `rusqlite`)
- A terminal with Unicode support

### Getting Started
```bash
git clone https://github.com/phucuong1112/sshl.git
cd sshl
cargo build
cargo test --all-features
```

## Code Style

- **Formatting**: `cargo fmt --all`
- **Linting**: `cargo clippy --all-features -- -D warnings`
- **No `unwrap()`** in production code — use `?` operator
- **Every module** with logic needs a `#[cfg(test)] mod tests` block

## Project Structure

```
src/
├── app/       — State machine, config, events
├── cli/       — Argument parsing, subcommands
├── clipboard/ — Cross-platform clipboard
├── search/    — Fuzzy matching, tag filtering
├── ssh/       — Config parsing, command building
├── storage/   — SQLite, history, migrations
├── sync/      — GitHub Gist API
├── ui/        — TUI components, themes, layout
└── utils/     — Errors, keymaps, logging
```

## Testing

```bash
cargo test --all-features          # All tests
cargo test ssh::                   # Module-specific
cargo test --test config_parsing   # Integration test
cargo bench                        # Benchmarks
```

### Test Guidelines
- Use `tempfile` for filesystem tests
- Use `:memory:` SQLite for database tests
- Never make real network requests
- Aim for 85%+ coverage on new code

## Pull Request Checklist

- [ ] Tests pass: `cargo test --all-features`
- [ ] No clippy warnings: `cargo clippy --all-features -- -D warnings`
- [ ] Code formatted: `cargo fmt --all -- --check`
- [ ] Documentation updated (if applicable)
- [ ] Commit messages follow conventional format

## Commit Convention

```
feat: add sort by frequency
fix: handle empty SSH config gracefully
docs: update keybinding reference
test: add fuzzy search edge cases
refactor: extract modal rendering
perf: optimize config parsing for large files
chore: update dependencies
```
