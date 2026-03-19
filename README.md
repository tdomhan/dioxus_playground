# drag_and_drop_test

Minimal Dioxus drag-and-drop reproduction for comparing desktop webview behavior with the web platform.

## Run

```bash
dx serve --platform desktop
dx serve --platform web
```

## What it contains

- draggable floating add button
- floating drop target
- toggle to switch between Rust-managed and JS-created drop target
- event log for drag/drop sequencing

The UI content is intentionally synthetic and does not contain application data.
