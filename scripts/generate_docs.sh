#!/bin/bash
# Generate Rust API documentation
set -e

echo "Generating documentation..."
cargo doc --no-deps --all-features

echo "Documentation generated at target/doc/sshl/index.html"
