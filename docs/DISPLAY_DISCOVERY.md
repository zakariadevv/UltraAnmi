# Display discovery

The display discovery layer returns owned metadata only. It does not start a capture session, allocate frame buffers, or read pixels back from the GPU.

On Windows, enumeration currently delegates monitor metadata lookup to `windows-capture 2.0.1`. The application receives a stable `DisplayInfo` value containing the one-based index, device name, optional friendly name, current dimensions, refresh rate, and primary-display flag.

Capture selection must use the device identity/index from this result and must re-enumerate after display topology changes. A display can disappear between discovery and capture startup, so capture startup must still handle stale selections.
