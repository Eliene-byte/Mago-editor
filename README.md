# Mago Editor

A lightweight desktop video editor built with Rust and egui.

## First milestone

This initial foundation delivers the dark, green-accented home workspace:

- Home dashboard inspired by the quick workflow of modern video editors.
- Sidebar navigation for Home, Projects and Templates.
- New-project dialog with name and resolution selection.
- In-session recent-project cards.
- Lightweight native UI with Rust and eframe/egui.

The editor and media pipeline are not implemented yet. Project persistence, media import, timeline editing and rendering are planned for later milestones.

## Technology

- Rust
- eframe / egui (native desktop UI)

## Build

Install a stable Rust toolchain, then run:

```bash
cargo run
```

Optimized build:

```bash
cargo build --release
```

The development profile favors short compile cycles. The release profile uses moderate optimization without link-time optimization to keep builds practical.

## Project principles

1. Keep the application responsive on low-end hardware.
2. Load and process media only when needed.
3. Prefer small, testable Rust modules.
4. Never present a UI control as implemented unless it performs its advertised action.
