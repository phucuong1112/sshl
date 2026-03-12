# User Guide

## Installation

### From Source
```bash
git clone https://github.com/phucuong1112/sshl.git
cd sshl
cargo install --path .
```

### From crates.io
```bash
cargo install sshl
```

## Quick Start

1. Ensure you have `~/.ssh/config` with Host entries
2. Run `sshl`
3. Navigate with `j`/`k`, connect with `Enter`, search with `/`

## Layout

```
┌──────────────────────────────────────────────────────────────┐
│ 🔍 Search: [type here...]                         sshl v0.1 │
├─────────────────────────────────┬────────────────────────────┤
│ NAME         HOST      USER  LA │ Preview: selected-host     │
│──────────────────────────────── │────────────────────────────│
│►prod-web-01   10.0.1.5  deploy -│ Host: prod-web-01          │
│ prod-web-02   10.0.1.6  deploy -│ HostName: 10.0.1.5         │
│ staging-db    10.0.2.1  admin  -│ User: deploy               │
│ dev-api       10.0.3.2  dev    -│ Port: 22                   │
├─────────────────────────────────┴────────────────────────────┤
│ 1:Search 2:Table | j/k:Nav Enter:Connect f:Forward y:Yank   │
└──────────────────────────────────────────────────────────────┘
```

## Keybindings

### Navigation
| Key | Action |
|-----|--------|
| `j` / `↓` / `Ctrl+j` | Move down |
| `k` / `↑` / `Ctrl+k` | Move up |
| `1` | Focus search bar |
| `2` | Focus table |

### Modes
| Key | Action |
|-----|--------|
| `/` or `i` | Enter search (Insert) mode |
| `Esc` | Exit current mode / close modal |
| `q` or `Ctrl+c` | Quit |

### Actions
| Key | Action |
|-----|--------|
| `Enter` | Connect to selected host via SSH |
| `f` | Open port forwarding modal |
| `e` | Edit host in `$EDITOR` |

### Yank Menu (press `y` then...)
| Key | Action |
|-----|--------|
| `y` | Copy hostname to clipboard |
| `h` | Copy host (IP/hostname) to clipboard |
| `s` | Copy SSH command to clipboard |
| `f` | Copy port forwarding command |
| `c` | Copy raw SSH config block |

### Sort Menu (press `,` then...)
| Key | Action |
|-----|--------|
| `m` / `M` | Sort by recent / reverse |
| `a` / `A` | Sort alphabetically / reverse |
| `f` / `F` | Sort by frequency / reverse |

## Tag System

Add tags to SSH config hosts using special comments:

```ssh-config
# tag: prod, web, critical
Host prod-web-01
  HostName 10.0.1.5
  User deploy

Host internal-db # tag: prod, db
  HostName 10.1.0.5
  ProxyJump bastion
```

Tags support:
- Above-line comments: `# tag: prod, web`
- Inline comments: `Host name # tag: prod`
- Multiple tags per line, comma-separated

### Tag Filtering

In the search bar, use `tag:` prefix:
- `tag:prod` — Show only hosts tagged "prod"
- `tag:prod,web` — Show hosts with both tags
- `web tag:prod` — Fuzzy search "web" + tag filter "prod"

## Configuration

Config file: `~/.config/sshl/config.toml`

### Key Settings

```toml
[general]
editor = "nvim"

[theme]
preset = "tokyonight"  # or "catppuccin", "gruvbox", "custom"

[sorting]
default = "recent"

[tags]
prod = "#FF5555"
dev = "#50FA7B"
```

### CLI Config Commands

```bash
sshl config validate    # Check config for errors
sshl config show        # Print current configuration
sshl config edit        # Open in $EDITOR
sshl config reset       # Restore defaults
```

## Gist Sync

Backup your SSH config to a GitHub Secret Gist:

```bash
sshl gist auth          # Store GitHub PAT
sshl gist push          # Upload config
sshl gist pull --backup # Download config (with backup)
sshl gist status        # Check sync status
```

## FAQ

**Q: sshl can't find my SSH config?**
A: Ensure `~/.ssh/config` exists. Override with `SSHL_CONFIG` env var.
