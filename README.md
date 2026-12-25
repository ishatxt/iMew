# iMew

Ultra-fast, native Rust desktop cat companion for AI coding agents — built by [ishatxt](https://github.com/ishatxt).

Zero Electron. Tiny footprint. Reacts live to Claude Code, Cursor, Antigravity, Codex, and Kiro with typing paws, cursor tracking, petting/purring, Pomodoro timer, reminders, sound effects, and a built-in pattern editor.

**Website:** https://ishatxt.github.io/iMew/  
**Releases:** https://github.com/ishatxt/iMew/releases/latest

## Downloads

Prebuilt binaries are published automatically to [GitHub Releases](https://github.com/ishatxt/iMew/releases/latest) whenever a `v*` tag is pushed (along with `SHA256SUMS.txt`).

### Linux (`x86_64`)
- **AppImage:** `iMew-linux-x86_64.AppImage` ([latest release](https://github.com/ishatxt/iMew/releases/latest))
  ```bash
  chmod +x iMew-linux-x86_64.AppImage && ./iMew-linux-x86_64.AppImage
  ```
- **Tarball:** `iMew-linux-x86_64.tar.gz` ([latest release](https://github.com/ishatxt/iMew/releases/latest))

> On Wayland sessions, launch with `WINIT_UNIX_BACKEND=x11` if you want full X11 overlay positioning, click-through, and global hooks.

### Windows (`x86_64`)
- **Portable Zip:** `iMew-windows-x86_64.zip` ([latest release](https://github.com/ishatxt/iMew/releases/latest))  
  Extract the zip and run `imew.exe`.

### macOS (`arm64` & `x86_64`)
- **Apple Silicon (M1/M2/M3/M4):** `iMew-macos-arm64.dmg` ([latest release](https://github.com/ishatxt/iMew/releases/latest))
- **Intel:** `iMew-macos-x86_64.dmg` ([latest release](https://github.com/ishatxt/iMew/releases/latest))  
  Open the DMG and drag `iMew.app` into `/Applications`.

## Build from Source

### Linux Mint / Ubuntu / Debian
```bash
git clone https://github.com/ishatxt/iMew.git
cd iMew
./scripts/install-linux.sh
~/.local/bin/imew install-hooks
~/.local/bin/imew
```

### Cargo (Cross-Platform)
```bash
cargo build --release
```

## AI Agent Hooks

```bash
imew install-hooks   # Patch Claude Code, Cursor, and Antigravity configs
imew check-hooks     # Verify installed hooks
```

## Author

Developed by **ishatxt** — https://github.com/ishatxt/iMew
