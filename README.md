# Omni

Omni is a portable Windows x64 tray app for clipboard history, shortcut buttons, snippets, Vikunja tasks and offline dictation.

## Get started

1. Download the Windows ZIP and its `.sha256` file from [Releases](https://github.com/awimcs/omni/releases). Omni is unsigned. Compare `Get-FileHash .\Omni-*-windows-x64.zip -Algorithm SHA256` with the published checksum.
2. Extract the ZIP to a folder you control. Keep `runtime` beside `omni.exe`. Install [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) if missing.
3. Run `omni.exe`. Open the gear to set hotkeys, startup behavior and appearance. Start with Windows and Start minimized are independent and both default to off.

**X hides Omni.** Clipboard capture continues in the tray. Click the tray icon to reopen. Right-click and choose **Quit** to stop capture and clear clips and unsent drafts. Quit before upgrading. Keep `models` and replace the executable and runtime together.

## Everyday use

- **Clipboard** stores the last 10 (default), 15 or 20 items in memory. Edit text inline, select part and press Ctrl+C, or double-click to copy a whole item. Copying matching text or an identical image moves it to the top.
- **Buttons** launch apps, URLs, scripts and commands. In Settings → Buttons, click to edit or drag across rows to reorder. Hold near the top or bottom to scroll. Drop to save or press Esc to cancel. Review imports carefully. Exports contain plaintext actions and paths.
- **Snippets** open from the bookmark. Press 1-9 to copy by position.
- **Tasks** require a Vikunja server, project ID and API token. Leave masked credentials blank to retain them. Use the first line for the title and trailing `#tags` for labels. Paste screenshots with Ctrl+V. After an uncertain send, check Vikunja before retrying.
- **[Dictation](docs/speech.md)** requires a separate model. Hold Ctrl+Space to speak and release to insert text.

Preferences and snippets stay in your Windows profile. Connection secrets use Windows Credential Manager. Moving Omni to another PC leaves these behind. If you move the executable, re-enable Windows startup at the new location.

## Build and deploy

Use [stable Rust](https://rustup.rs/) (`x86_64-pc-windows-msvc`), [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) with Desktop development with C++ and a Windows SDK.

```powershell
cargo build --locked --release --manifest-path src-tauri/Cargo.toml
```

The default output is `src-tauri/target/release/omni.exe`. For local deployment and packaging see [AGENTS.md](AGENTS.md).

[License](LICENSE) | [Third-party notices](THIRD_PARTY_NOTICES.md) | [Security](SECURITY.md)
