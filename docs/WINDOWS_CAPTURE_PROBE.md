# Windows Graphics Capture probe

The `capture_probe` example is a diagnostic tool for validating a Windows
Graphics Capture session on a real Windows desktop. It captures exactly one
frame and writes it as a PNG.

## Commands

List connected displays:

```powershell
cargo run --example capture_probe -- --list-displays
```

Capture one frame from the primary display:

```powershell
cargo run --example capture_probe
```

Capture from a specific one-based display index:

```powershell
cargo run --example capture_probe -- --display-index 2
```

Choose the output file:

```powershell
cargo run --example capture_probe -- --display-index 2 --output second-monitor.png
```

Use `--help` to display the supported arguments. A stale or unavailable display
index is an error; the probe never silently switches to another monitor.

## Scope and limitations

- This is a one-frame diagnostic probe, not the recorder's production pipeline.
- Saving PNG uses a CPU-readable frame path and can require GPU-to-CPU readback.
- It does not demonstrate zero-copy encoder interop, sustained frame throughput,
  audio capture, pause/resume, or hardware video encoding.
- Run it on the target Windows machine to verify actual capture permissions,
  display selection, and output image validity. Windows CI only checks compilation
  and automated tests; it cannot prove desktop capture works on a user's machine.
