# ULTRALIGHT

Native Windows screen recorder built with Rust and Slint.

> Status: early foundation. Capture, encoding, audio, and AI upscaling are not implemented yet.

## Goals

- Native Windows 10/11 application; no Electron or browser-based UI.
- Low-overhead screen capture with explicit performance diagnostics.
- Hardware-accelerated video encoding when available, with verified fallback behavior.
- System audio and microphone capture with synchronized timestamps.
- Optional post-recording AI upscaling through ONNX Runtime.

## Current architecture

- `src/`: application entry point and core modules.
- `ui/`: Slint user interface.
- `docs/`: architecture decisions and implementation plan.

## Development

The initial target is Windows x64 with the MSVC Rust toolchain.

```powershell
rustup target add x86_64-pc-windows-msvc
cargo check
cargo run
```

## Truthful capability status

The initial commit is a project scaffold only. It does not yet capture the desktop, encode video, record audio, or run AI models. Hardware capabilities will be reported only after runtime probing and tests.

## License

License selection is pending.
