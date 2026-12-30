# Build and deploy

Use [stable Rust](https://rustup.rs/) (`x86_64-pc-windows-msvc`), [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) with Desktop development with C++ and a Windows SDK.

From the repository root, run

```powershell
cargo build --locked --release --manifest-path src-tauri/Cargo.toml
```

The default output is `src-tauri/target/release/omni.exe`. For local deployment and packaging see [AGENTS.md](../AGENTS.md).
