#!/bin/bash
# Setup development environment for sshl
set -e

echo "Setting up sshl development environment..."

# Check Rust installation
if ! command -v cargo &> /dev/null; then
    echo "Rust not found. Install from https://rustup.rs/"
    exit 1
fi

echo "Rust version: $(rustc --version)"

# Install development tools
echo "Installing development tools..."
rustup component add clippy rustfmt

# Build project
echo "Building project..."
cargo build

# Run tests
echo "Running tests..."
cargo test --all-features

# Run clippy
echo "Running clippy..."
cargo clippy --all-features -- -D warnings

echo "Development environment ready!"
