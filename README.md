# sshl - SSH Lazy

A high-performance, TUI-based SSH connection manager written in Rust. sshl acts as an intelligent, Vim-inspired wrapper for the native `~/.ssh/config` file.

![Demo](docs/demo.gif)

## Features

- **Fuzzy Search** — Instantly find hosts by name, hostname, user, or tags
- **Vim-style Navigation** — `j/k`, `/` to search, `Enter` to connect
- **Smart Health Checks** — Async TCP ping with viewport-aware throttling
- **Tag System** — Organize hosts with inline tags (`# tag: prod, web`)
- **Port Forwarding** — Visual modal for SSH tunnel setup
- **Theme System** — Tokyo Night, Catppuccin, Gruvbox presets + custom themes
- **Gist Sync** — Backup/restore SSH config via GitHub Secret Gist
- **History Tracking** — SQLite-based usage frequency and last-used timestamps
- **Preview Pane** — Detailed host information at a glance
- **WhichKey-style Menus** — Discoverable keybindings with contextual help

## Requirements

You need to have `ssh` installed and accessible from your terminal.

## Installation

### From releases

Prebuilt binaries for Linux, macOS, and Windows are available at [GitHub Releases](https://github.com/phucuong1112/sshl/releases).

Download the appropriate binary for your platform:
- `sshl-linux-amd64` — Linux x86_64
- `sshl-linux-amd64-musl` — Linux x86_64 (musl)
- `sshl-linux-arm64` — Linux ARM64
- `sshl-darwin-amd64` — macOS Intel
- `sshl-darwin-arm64` — macOS Apple Silicon
- `sshl-windows-amd64.exe` — Windows x86_64

### Homebrew (macOS/Linux)

```bash
# Coming soon
brew install sshl
```

### Cargo (from source)

```bash
# From source
cargo install --path .

# Or via crates.io (when published)
cargo install sshl
```

### Arch Linux

```bash
# Coming soon - available in AUR
yay -S sshl
```

### Debian/Ubuntu

Download the `.deb` package from [releases](https://github.com/phucuong1112/sshl/releases):

```bash
sudo dpkg -i sshl-linux-amd64.deb
```

### NixOS / Nix

#### As a Flake

```bash
nix profile install 'github:phucuong1112/sshl'
```

#### In your NixOS configuration

```nix
environment.systemPackages = with pkgs; [ sshl ];
```

#### In your Home Manager configuration

```nix
home.packages = with pkgs; [ sshl ];
```

### Windows

Download `sshl-windows-amd64.exe` from [releases](https://github.com/phucuong1112/sshl/releases) and add it to your PATH.

## Quick Start

1. Ensure you have an `~/.ssh/config` file with Host entries
2. Run `sshl` to launch the TUI
3. Use `j`/`k` to navigate, `Enter` to connect, `/` to search

## Keybindings

| Key | Mode | Action |
|-----|------|--------|
| `1` / `2` | Global | Switch focus: Search / Table |
| `/` or `i` | Global | Enter search mode |
| `Esc` | Global | Exit mode / Close modal |
| `j` / `k` | Normal | Navigate table |
| `Enter` | Normal | Connect via SSH |
| `y` | Normal | Yank menu: `y`=hostname, `c`=command, `f`=forward |
| `f` | Normal | Port forwarding modal |
| `,` | Normal | Sort menu |
| `e` | Normal | Edit host in `$EDITOR` |
| `q` | Normal | Quit |

## Tag System

Add tags to your SSH config hosts using comments:

```ssh-config
# tag: prod, web, critical
Host prod-web-01
  HostName 10.0.1.5
  User deploy

Host internal-db # tag: prod, db
  HostName 10.1.0.5
  ProxyJump bastion
```

Configure tag colors in `~/.config/sshl/config.toml`:

```toml
[tags]
prod = "#FF5555"
staging = "#F1FA8C"
dev = "#50FA7B"
```

## Configuration

sshl uses `~/.config/sshl/config.toml` for configuration. Run `sshl config show` to see current settings, or `sshl config edit` to open in your editor.

See [docs/user-guide.md](docs/user-guide.md) for full configuration reference.

## CLI Commands

```bash
sshl                          # Launch TUI
sshl --theme gruvbox          # Launch with specific theme
sshl config validate          # Validate config
sshl config show              # Show current config
sshl config edit              # Edit config in $EDITOR
sshl config reset             # Reset to defaults
sshl gist push                # Push config to GitHub Gist
sshl gist pull --backup       # Pull config from Gist
sshl db stats                 # Show database statistics
sshl db clear-history         # Clear connection history
```

## Themes

Three built-in presets:

- **Tokyo Night** (default)
- **Catppuccin**
- **Gruvbox**

See [docs/themes.md](docs/themes.md) for customization guide.

## Documentation

- [User Guide](docs/user-guide.md)
- [Keybindings](docs/key-binding.md) — Vim-style keybinding reference
- [Architecture](docs/architecture.md)
- [Themes](docs/themes.md)
- [Testing](docs/testing.md)
- [Contributing](docs/contributing.md)
- [Troubleshooting](docs/troubleshooting.md)
- [API Reference](docs/api.md)

## Development

```bash
# Setup
git clone https://github.com/phucuong1112/sshl.git
cd sshl
cargo build

# Run tests
cargo test --all-features

# Run with clippy
cargo clippy --all-features -- -D warnings

# Format
cargo fmt

# Benchmarks
cargo bench

# Launch TUI
cargo run

# With specific theme
cargo run -- --theme gruvbox
 
# View configuration
cargo run -- config show
 
# Validate configuration
cargo run -- config validate
 
# Database statistics
cargo run -- db stats
```

## License

MIT — see [LICENSE](LICENSE)
