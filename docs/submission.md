# Submission

How to build, check and upload Paradigm Shift to itch.io for GitHub Game Off 2026.

Last verified: 2026-11-29

The jam closes on 2026-12-01 at 13:37 PST (21:37 UTC on the same day). Uploading and submitting are manual steps that the author does; nothing in this repository publishes the game.

## 1. Build the package

```bash
SHARE_URL=https://<your-itch-user>.itch.io/paradigm-shift make web
```

- `SHARE_URL` is optional. When set, the concept card's share button includes that link; without it, the shared text has no link. Use the final itch.io page address.
- `make web` builds into `build/web` with its own Cargo target folder (`target/web`), so it does not disturb `make serve` on port 4173. The first run compiles Bevy for the web from scratch and takes several minutes.
- The build replaces absolute local paths in the WebAssembly with neutral names (`--remap-path-prefix`) and fails if any path under your home folder is left.
- The result is `build/paradigm-shift-web.zip` with `index.html`, one `.js` and one `.wasm` file at the top level.
- `index.html` shows a loading screen until the Bevy app initializes; verify that it disappears and the title appears in the browser.
- On Chrome and Firefox, open Settings and press **Test sound** after the first user gesture; confirm the effect is audible on the target device. Chrome may report that its audio context starts suspended before this gesture.
- Start a level, presentation or profile question; verify the top-right **Pause** button and Escape open the overlay, Settings returns to the same screen, and Continue resumes play.
- In the profile question, type a name directly after the page opens, then confirm with Enter and with the button on a second run.

## 2. Check it before uploading

```bash
unzip -l build/paradigm-shift-web.zip           # index.html at the top level, no .stage or .trunk-lock
grep -c "$HOME" build/web/*.wasm                # 0
cd build/web && python3 -m http.server 4180     # then open http://localhost:4180
```

Play the title screen, level 2, level 6 and one challenge. On a phone, open the same page over the local network or use the itch.io draft page in step 3.

## 3. Upload to itch.io

1. Create a new project (or open the existing one) with **Kind of project: HTML**.
2. Upload `build/paradigm-shift-web.zip` and tick **This file will be played in the browser**.
3. Embed options: viewport **960 × 600**, tick **Mobile friendly** (orientation: Default), tick **Fullscreen button**, and leave **Automatically start on page load** off so the first tap also allows sound.
4. Leave the project as **Draft** or **Restricted**, open its page, and play it on a desktop browser and on a real phone.
5. In the description, include the AI disclosure from the README and note that the German and Spanish texts have not been reviewed by native speakers.
6. Make the page public, then submit it on the jam page: <https://itch.io/jam/game-off-2026>. The repository must be public on GitHub as well.

## Our own server

The same build is served at https://paradigm-shift.seriousdesign.net, to test on phones without itch.io. Build with that address as the share link, then upload:

```bash
SHARE_URL=https://paradigm-shift.seriousdesign.net make web
make deploy   # rsync to vps-daniel:/var/www/sites/paradigm-shift/public, keeping the previous version in public.previous
```

To roll back, on the server: `mv public public.bad && mv public.previous public`. The Apache vhost (`/etc/apache2/sites-available/paradigm-shift.seriousdesign.net.conf`) serves `.wasm` as `application/wasm`, compresses it (about 30 MB raw, 8 MB sent) and caches the hashed `.js` and `.wasm` for a year while `index.html` is always revalidated, so a new deploy shows up on the next reload. Add `?dev=1` to the address to turn on development mode on a phone, `?dev=0` to turn it off.

## 4. After submitting

Record the version, the itch.io address and the validation results in `CHANGELOG.md`, tag the submitted commit as `v0.2.0` (annotated), and push only when you decide to.
