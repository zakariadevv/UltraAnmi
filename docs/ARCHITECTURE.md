# Architecture

## Runtime boundaries

- **UI (Slint):** presentation and user intent only. Never transports raw video frames.
- **Application core:** owns recording state, configuration, cancellation, and lifecycle.
- **Capture:** Windows Graphics Capture / DXGI acquisition. The production path must preserve GPU resources where possible.
- **Pipeline:** bounded channels, explicit backpressure, reusable buffers, monotonic timestamps.
- **Encoder:** Media Foundation transform discovery and capability probing; select a hardware MFT only after verifying its actual activation and output.
- **Audio:** WASAPI loopback and microphone streams with a shared monotonic timeline.
- **Mux/export:** finalize playable containers and recover safely from interrupted sessions.
- **Enhancer:** separate post-recording ONNX Runtime process/task; never runs in the live capture path.
- **Diagnostics:** report measured capture/encode FPS, dropped frames, queue depth, latency, and encoder identity.

## Initial implementation order

1. Build and launch the Slint shell on Windows x64.
2. Add Windows capability diagnostics and monitor enumeration.
3. Implement capture prototype and measure GPU-to-CPU transfer costs.
4. Implement Media Foundation encoder probing and a short playable test file.
5. Add bounded capture-to-encode pipeline and timestamp validation.
6. Add WASAPI loopback and microphone synchronization.
7. Add pause/resume, hotkeys, multi-monitor and recovery.
8. Add optional ONNX Runtime enhancement after the recording path is stable.

## Engineering gates

- Never label an encoder as hardware accelerated without runtime evidence.
- Never claim 4K/60 support without a sustained test on the target hardware.
- Never claim AI detail recovery; upscaling estimates plausible detail.
- Keep temporary recordings recoverable until final muxing succeeds.
- All queues must be bounded and expose overflow/drop metrics.

## Current status

Only the application shell and repository foundation are present. Capture, encoding, audio, export, diagnostics, and AI enhancement remain unimplemented.
