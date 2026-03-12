# Architecture

## Overview

sshl is built with a component-based architecture using Rust. The application follows several key design patterns to ensure maintainability, testability, and performance.

## Design Patterns

### State Machine Pattern
The application uses an enum-based state machine to manage UI modes:

```
Normal → Insert (via '/' or 'i')
Normal → Pending(Yank|Sort) (via 'y', ',')
Normal → Modal(PortForwarding) (via 'f')
Any → Normal (via 'Esc')
Pending → Normal (after action or 3s timeout)
```

### Component-Based Architecture
Each concern is separated into its own module:
- **ConfigParser** — Parses `~/.ssh/config` with Include support
- **MetadataExtractor** — Extracts tags from comments
- **ThemeManager** — Theme loading with preset and custom support
- **HistoryTracker** — SQLite-based usage tracking
- **GistSync** — GitHub Secret Gist integration
- **ClipboardManager** — Cross-platform clipboard operations

### Repository Pattern
Data access is abstracted through repository interfaces:
- `HistoryRepository` — Connection history CRUD
- `LatencyRepository` — Health check cache
- `GistRepository` — GitHub Gist API

### Builder Pattern
SSH commands are constructed using `SshCommandBuilder`:
```rust
SshCommandBuilder::new("prod-web")
    .user("deploy")
    .port(2222)
    .identity_file("~/.ssh/prod")
    .build_string()
// → "ssh -l deploy -p 2222 -i ~/.ssh/prod prod-web"
```

## Module Structure

```
src/
├── app/          # Application state machine and configuration
├── cli/          # CLI argument parsing and subcommands
├── clipboard/    # Cross-platform clipboard operations
├── search/       # Fuzzy search and tag filtering
├── ssh/          # SSH config parsing, command building, execution
├── storage/      # SQLite database, history, migrations
├── sync/         # GitHub Gist sync, auth, conflict detection
├── ui/           # TUI layout, components, themes, rendering
└── utils/        # Error types, keymaps, logging
```

## Data Flow

1. **Startup**: Parse `~/.ssh/config` → Load app config → Open SQLite DB → Initialize TUI
2. **Event Loop**: Poll events → Map to actions → Update state → Render frame
3. **Search**: Keystroke → Fuzzy match + tag filter → Update filtered hosts → Re-render table

## Database Schema

Two main tables in SQLite (`~/.local/share/sshl/sshl.db`):
- `connections` — Host name, last connected timestamp, connection count
- `latency_cache` — Host name, IP, port, status, latency, checked timestamp

## Configuration Priority

1. Default values (hardcoded)
2. Preset theme (if specified)
3. User config (`~/.config/sshl/config.toml`)
4. Environment variables (`$EDITOR`, `$SSHL_CONFIG`)
5. CLI flags (`--theme`, `--config`)
