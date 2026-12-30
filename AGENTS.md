# Omni development

Read [README.md](README.md) before editing. Maintain user-facing behavior, defaults and setup there, durable constraints here. Keep changes scoped. Discuss ideas and walkthroughs before implementation. Treat reference apps as read-only, inspect relevant source only and keep Omni independent of them.

## Maintainer workflow

- The user handles functional testing unless explicitly requested for a specific issue. Default checks are formatting, syntax, compilation and file verification. Do not launch Omni, drive a browser or desktop, access the mic or clipboard, send tasks, run shortcuts or trigger UAC. For requested native reproduction verify Windows behavior. Keep executable checks under the configured build directory.
- Browser-only iteration stays isolated from native behavior until approval. Open `ui/index.html` directly for preview. Esc leaves simulated Speech settings. `ui/preview.js` also runs in production. Preserve script order and browser guards.
- For compilation alone use locked Cargo. For code/UI changes check the toolchain and ignored `deploy.local.toml` first. If absent ask once for the destination and use `deploy.example.toml`. The user installs tools manually. No elevation, policy changes or speech downloads by default.
- Run `.\deploy.ps1` from the root after code/UI changes. Use `-Release` on request. Only stop a PID matching the exact deployed or build executable path. Closing loses RAM-only data. Preserve runtime, models, settings and startup registration. Verify the deployed hash, link the portable executable and report checks and limitations briefly. Skip builds for docs alone.
- The header tints `ui/icon.svg` with the theme accent. Regenerate `src-tauri/icons/icon.ico` in blue at 16-256 px, 256 first. If Cargo skips an icon change, touch `src-tauri/build.rs` and rebuild.

## Constraints

- Keep Tauri 2, native actions in Rust, narrow permissions and dependency-free HTML/CSS/JS. Preserve `dev.omni.desktop` and migrate saved preferences. Keep General first, compact accessible controls, four button columns, scrolling, gradient border and all 20 themes. Use palette variables and fixed Appearance samples. Never clone user data. Preserve keyboard focus cues without lingering action highlights.
- Use Tauri visibility APIs. Win32 `ShowWindow` desynchronizes tray state. Preserve the 1 px inset for fractional scaling. Distinguish hidden, minimized, maximized and normal states. Restore prior state after Tasks or Snippets. Temporary resizing must preserve manual dimensions. Separate tray startup, autostart and explicit reopen. Keep Esc, mouse Back, cursor placement within monitor bounds and matching recorder/native validation. Conflicts retain working hotkeys.
- Keep clipboard history empty at startup, RAM-only and non-executable. Never export or sync it. Await clipboard worker replies asynchronously. Preserve partial selection. Promote and retimestamp only after successful copy. Match across all rows using exact edited text or full-resolution dimensions and pixels. Preserve unrelated rows and original images.
- Only explicit activation of saved shortcuts may execute actions. Use per-button UAC. Validate saved and imported PNGs identically, render decoded pixels only and never fetch configured icon URLs.
- Keep drafts, pasted task images and recordings in RAM. Store secrets in per-user Credential Manager. Never log, export or document tokens. Only Vikunja sends tasks. Disable unsupported destinations and prevent duplicate retries after uncertain creation.
- Keep dictation local, opt-in and non-activating. Preserve focus and clipboard. Separate user-initiated downloads from activation. Use official HTTPS links without pinned model sizes or hashes. Extract only known files including separate encoder weights. Never delete external or active models.

## Portable release

Align Cargo, lockfile, Tauri and changelog versions. Check [notices](THIRD_PARTY_NOTICES.md) against the toolchain, dependencies and [runtime](docs/speech.md). After release deployment run `python package.py` with Python 3.11+. Review the ZIP and SHA-256 under the deployment folder's `target/releases` and check staged files for private data. Leave publication to the user.
