# Mago Editor

A lightweight desktop video editor foundation built with Rust and egui.

## Current milestone — FFmpeg preview engine

- Native multi-file import for video, audio and image assets.
- Media library populated from files selected by the user.
- Accurate audio/video duration probing through FFprobe when installed.
- FFmpeg-powered video/image frame extraction for the preview.
- Preview decoding runs on a background thread so the UI is not blocked by frame extraction.
- Preview refreshes while scrubbing and playing, at up to five frame requests per second.
- Add media items to a data-backed timeline; select, split and delete clips.
- Scrub the playhead and run the timeline clock.
- Save and reopen editable `.mago` project files.
- Configurable project resolution.

## Portable Windows executable

The GitHub Actions workflow creates a Windows x64 portable ZIP named
`MagoEditor-Windows-x64-Portable.zip`. Extract it and run `MagoEditor.exe`;
no installer is used. The package is published as a workflow artifact for
30 days after a successful build.

FFmpeg is not bundled. Install FFmpeg separately and add its `bin` folder
to PATH to enable video frame preview and accurate media duration.

## FFmpeg requirement

Install a recent FFmpeg build that includes both **ffmpeg** and **ffprobe**, and make sure both commands are available through your system PATH. Restart Mago Editor after installation.

The preview currently extracts still frames on demand. This is an initial, lightweight decoding engine—not yet a real-time hardware-accelerated playback pipeline. Audio playback, multi-track compositing, effects processing and MP4 export are not implemented yet. Export is intentionally not presented as working until the render pipeline is complete.

If FFmpeg is unavailable, media can still be imported and arranged, but the preview will show an installation/error message. Audio/video duration falls back to five seconds if FFprobe is unavailable.

## Technology

- Rust
- eframe / egui for the native UI
- rfd for native file dialogs
- serde / serde_json for project serialization
- FFmpeg / FFprobe as optional external media tools
- image (PNG decoder) for decoded preview frames

## Build

Install a stable Rust toolchain, then run:

```bash
cargo run
```

Optimized build:

```bash
cargo build --release
```

## Project principles

1. Keep the application responsive on low-end hardware.
2. Decode media on demand and outside the UI thread.
3. Keep project data separate from UI state.
4. Prefer small, testable Rust modules.
5. Never present a UI control as implemented unless it performs its advertised action.
