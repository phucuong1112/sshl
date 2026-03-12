#!/bin/bash
# Install sshl from source
set -e

echo "Building sshl..."
cargo build --release

echo "Installing sshl..."
cargo install --path .

echo "sshl installed successfully!"
echo "Run 'sshl' to get started."
