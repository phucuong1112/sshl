# Contributing to sshl

Thank you for your interest in contributing to sshl!

## Development Setup

1. Install Rust (stable): https://rustup.rs/
2. Clone the repository:
   ```bash
   git clone https://github.com/phucuong1112/sshl.git
   cd sshl
   ```
3. Build the project:
   ```bash
   cargo build
   ```
4. Run tests:
   ```bash
   cargo test --all-features
   ```

## Code Style

- Follow `rustfmt` formatting: `cargo fmt`
- Pass `clippy` with no warnings: `cargo clippy --all-features -- -D warnings`
- Every major logic component must have an associated `#[cfg(test)]` module
- Use `Result<T, SshlError>` everywhere — avoid `unwrap()` and `expect()` in production code
- Use the `?` operator for error propagation

## Pull Request Process

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Write tests for your changes
4. Ensure all tests pass: `cargo test --all-features`
5. Ensure no clippy warnings: `cargo clippy --all-features -- -D warnings`
6. Format your code: `cargo fmt`
7. Submit a pull request

## Testing Requirements

- **Unit tests** for all new logic modules
- **Integration tests** for end-to-end workflows
- Minimum 85% code coverage for new code
- Use `tempfile` for filesystem tests
- Use in-memory SQLite for database tests
- Mock network calls (never make real network requests in tests)

## Commit Messages

Use conventional commits:
- `feat:` New feature
- `fix:` Bug fix
- `docs:` Documentation
- `test:` Tests
- `refactor:` Code refactoring
- `perf:` Performance improvement
- `chore:` Build/tooling changes

## Reporting Issues

- Use GitHub Issues
- Include: steps to reproduce, expected behavior, actual behavior
- Include your OS, Rust version, and terminal emulator
