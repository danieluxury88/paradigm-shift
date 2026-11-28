# Changelog

## 0.2.0-preview.2 - 2026-11-28

- Added a large touch and mouse retry button to the out-of-lives screen; keyboard retry remains available with Enter.
- Kept the current world rules for what progress is lost when lives run out.

## 0.2.0-preview.1 - 2026-11-28

- Added on-screen platform controls for touch and mouse, while keeping keyboard input available.
- Added responsive camera framing so the full platform map fits the game window.
- Fixed the web startup panic caused by registering Bevy's button plugin twice.
- Added a localized title introduction and a large Start/Continue button for touch.
- Added gameplay architecture and first-playable-slice proposals for the next stage.
- Set the local web preview to port 4173 and disabled browser gestures over the game canvas.

This preview has been checked in a desktop browser and a mobile viewport simulation. It still needs a real-phone playthrough.
