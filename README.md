# Mago Editor

A lightweight desktop video editor foundation built with Rust and egui.

## Current milestone — real project workflow

- Native multi-file import for video, audio and image assets.
- Media library populated from files selected by the user.
- Optional duration probing through FFprobe (falls back to a safe placeholder duration when FFprobe is unavailable).
- Add media items to a real, data-backed timeline.
- Select, split and delete timeline clips.
- Scrub the playhead and run a basic timeline clock.
- Save and reopen editable `.mago` project files (JSON project format, versioned).
- Configurable project resolution.

## Important limitations

This milestone does **not** yet decode and display actual video frames, play source audio, or render/export a finished video. The preview currently shows the active clip identity and timeline position. Those capabilities require the media engine and FFmpeg integration, which are the next engineering milestone. Export is intentionally not presented as working yet.

FFprobe is optional. Install FFmpeg (which includes FFprobe) and make sure `ffprobe` is available on PATH to read accurate audio/video durations. Without it, imported audio/video items receive a temporary five-second duration until media probing is implemented internally.

## Technology

- Rust
- eframe / egui for the native UI
- rfd for native file dialogs
- serde / serde_json for project serialization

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
2. Load and process media only when needed.
3. Keep project data separate from UI state.
4. Prefer small, testable Rust modules.
5. Never present a UI control as implemented unless it performs its advertised action.
