# sshl Keybindings

Vim-inspired keybindings for terminal users.

## Modes

sshl operates in multiple modes, similar to Vim:

- **NORMAL** — Default mode for navigation and actions
- **INSERT** — Search/input mode (activated by `/` or `i`)
- **YANK** — Pending mode after pressing `y`
- **SORT** — Pending mode after pressing `,`

---

## Normal Mode

### Navigation

| Key | Action | Description |
|-----|--------|-------------|
| `j`, `↓` | `MoveDown` | Move selection down |
| `k`, `↑` | `MoveUp` | Move selection up |
| `Ctrl+j` | `MoveDown` | Move down (works in any mode) |
| `Ctrl+k` | `MoveUp` | Move up (works in any mode) |

### Focus Switching

| Key | Action | Description |
|-----|--------|-------------|
| `1` | `FocusSearch` | Focus search box |
| `2` | `FocusTable` | Focus connection table |

### Mode Switching

| Key | Action | Description |
|-----|--------|-------------|
| `/`, `i` | `EnterInsert` | Enter search/insert mode |
| `Esc` | `ExitMode` | Exit to Normal mode |

### Connection Actions

| Key | Action | Description |
|-----|--------|-------------|
| `Enter` | `Connect` | SSH connect to selected host |
| `f` | `PortForward` | Open port forwarding modal |
| `e` | `Edit` | Open SSH config in `$EDITOR` at host line |

### Display Controls

| Key | Action | Description |
|-----|--------|-------------|
| `p` | `TogglePreview` | Show/hide preview pane |

### Yank Menu (press `y`, then...)

| Key | Action | Description |
|-----|--------|-------------|
| `y` | `YankHostname` | Copy hostname to clipboard |
| `h` | `YankHost` | Copy host (IP/hostname) to clipboard |
| `s` | `YankCommand` | Copy SSH command to clipboard |
| `f` | `YankForward` | Copy port-forward command |
| `c` | `YankRaw` | Copy raw SSH config block |
| `Esc` | `ExitMode` | Cancel yank menu |

### Sort Menu (press `,`, then...)

| Key | Action | Description |
|-----|--------|-------------|
| `m` | `SortRecent` | Sort by most recent |
| `M` | `SortRecentReverse` | Sort by least recent |
| `a` | `SortAlphabetical` | Sort A-Z by name |
| `A` | `SortAlphabeticalReverse` | Sort Z-A by name |
| `f` | `SortFrequency` | Sort by connection frequency |
| `F` | `SortFrequencyReverse` | Sort by least connected |
| `Esc` | `ExitMode` | Cancel sort menu |

### System

| Key | Action | Description |
|-----|--------|-------------|
| `q` | `Quit` | Quit application |
| `Ctrl+c` | `Quit` | Force quit |
| `Esc Esc` | `Quit` | Double-tap Esc to quit (Normal mode only) |

---

## Insert Mode

When in search box (after pressing `/` or `i`):

| Key | Action | Description |
|-----|--------|-------------|
| `Ctrl+j` | `MoveDown` | Move selection down (without leaving insert) |
| `Ctrl+k` | `MoveUp` | Move selection up (without leaving insert) |
| `↑` | `MoveUp` | Move selection up |
| `↓` | `MoveDown` | Move selection down |
| `Enter` | `Connect` | Connect to selected host |
| `Esc` | `ExitMode` | Return to Normal mode |
| `Backspace` | — | Delete last character |
| Any char | — | Add to search query |

---

## Cheat Sheet (Quick Reference)

```
NORMAL MODE
─────────────────────────────────────────
Nav:     j/k/↑/↓      Move selection
         h/l/←/→      Move focus
         Ctrl+j/k     Move (works everywhere)
Focus:   1            Search box
         2            Table
Search:  /, i         Enter insert mode
Connect: Enter         SSH to host
Edit:    e            Edit in $EDITOR
Port:    f            Port forwarding
Yank:    y → y/h/s/f/c  Copy hostname/host(IP)/ssh-cmd/forward/raw
Sort:    , → m/M/a/A/f/F  Sort options
Preview: p            Toggle preview
Quit:    q, Ctrl+c, Esc Esc
─────────────────────────────────────────

INSERT MODE (searching)
─────────────────────────────────────────
Nav:     Ctrl+j/k     Move while typing
         ↑/↓          Move selection
Enter:   Connect
Esc:     Exit to Normal
─────────────────────────────────────────
```

---

## Vim Comparison

For Vim users transitioning to sshl:

| Vim | sshl | Notes |
|-----|------|-------|
| `j/k` | `j/k` | Navigation (same) |
| `h/l` | `h/l` | Movement (same) |
| `/` | `/` | Search (same) |
| `i` | `i` | Enter insert mode (same) |
| `Esc` | `Esc` | Exit mode (same) |
| `yy` | `y` then `y` | Yank hostname |
| `gg`/`G` | `,` then `m`/`M` | Sort by recent |
| `Ctrl+c` | `Ctrl+c` | Quit (same) |

---

## Customization

Keybindings are currently hardcoded. Custom keybinding configuration is planned for future releases.

## See Also

- [User Guide](user-guide.md) — Full configuration reference
- [README](../README.md) — Quick start and overview
