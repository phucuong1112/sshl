# Troubleshooting

## Common Issues

### sshl can't find SSH config
**Symptom**: No hosts shown in table.

**Solutions**:
- Verify `~/.ssh/config` exists and contains `Host` entries
- Check file permissions: `chmod 600 ~/.ssh/config`
- Override config path: `sshl --config /path/to/config` or set `SSHL_CONFIG` env var
- Wildcard-only entries (`Host *`) are skipped — you need named hosts

### Theme colors don't look right
**Symptom**: Colors appear wrong or as plain white.

**Solutions**:
- Ensure your terminal supports 24-bit (truecolor)
- Check `$TERM` is set correctly (e.g., `xterm-256color`)
- Test with: `echo -e "\033[38;2;255;0;0mRed\033[0m"`
- Try ANSI 256 colors instead of hex

### Database errors
**Symptom**: "Database error" or "Database locked" messages.

**Solutions**:
- Check permissions on `~/.local/share/sshl/`
- Run `sshl db vacuum` to optimize
- Delete and recreate: `rm ~/.local/share/sshl/sshl.db`
- Override path: `SSHL_DB=/tmp/sshl.db sshl`

### Clipboard not working
**Symptom**: Yank operations fail silently.

**Solutions**:
- **macOS**: Should work out of the box (uses `pbcopy`)
- **Linux X11**: Install `xclip` or `xsel`
- **Linux Wayland**: Install `wl-clipboard`
- **SSH session**: Clipboard may not be available

### Gist sync authentication fails
**Symptom**: "Authentication failed" when pushing/pulling.

**Solutions**:
- Regenerate PAT: https://github.com/settings/tokens
- Ensure token has `gist` scope
- Re-authenticate: `sshl gist auth`
- Check token hasn't expired

## Debug Mode

Enable verbose logging:

```toml
# In ~/.config/sshl/config.toml
[logging]
level = "debug"
file = "~/.local/share/sshl/sshl.log"
```

View logs:
```bash
tail -f ~/.local/share/sshl/sshl.log
```

## Platform-Specific Notes

### macOS
- Clipboard works via `pbcopy`/`pbpaste`
- Keyring uses macOS Keychain

### Linux
- Clipboard requires `xclip`/`xsel` (X11) or `wl-clipboard` (Wayland)
- Keyring uses `libsecret` or `kwallet`
- Ensure `DISPLAY` or `WAYLAND_DISPLAY` is set

### Windows (WSL)
- Use Windows Terminal for best color support
- Clipboard interop may require WSL2

## Reporting Bugs

Include the following when reporting issues:
- OS and version
- Terminal emulator
- Rust version (`rustc --version`)
- sshl version (`sshl --version`)
- Relevant log output
- Steps to reproduce
