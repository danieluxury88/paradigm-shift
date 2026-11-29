# Submission

How to build, check and upload Paradigm Shift to itch.io for GitHub Game Off 2026.

Last verified: 2026-11-29

The jam closes on 2026-12-01 at 13:37 PST (21:37 UTC on the same day). Uploading and submitting are manual steps that the author does; nothing in this repository publishes the game.

## 1. Build the package

```bash
SHARE_URL=https://<your-itch-user>.itch.io/paradigm-shift make web
```

- `SHARE_URL` is optional and currently unused by the player interface; sharing is not exposed in this preview.
- `make web` builds into `build/web` with its own Cargo target folder (`target/web`), so it does not disturb `make serve` on port 4173. The first run compiles Bevy for the web from scratch and takes several minutes.
- The build replaces absolute local paths in the WebAssembly with neutral names (`--remap-path-prefix`) and fails if any path under your home folder is left.
- The result is `build/paradigm-shift-web.zip` with `index.html`, one `.js`, one `.wasm`, `favicon.svg`, `llms.txt` and `ProtestGuerrilla-OFL.txt` at the top level; the PHP feedback receiver is deployed only to our server and excluded from the itch.io zip.
- `index.html` shows a loading screen until the Bevy app initializes; verify that it disappears and the title appears in the browser.
- Tap **Enable sound** on the page to unlock browser audio and hear a short confirmation tone. There is no separate browser permission for speaker output. On iPhone, turn off Silent mode if Web Audio is inaudible; Settings also has **Test sound**. A mobile browser may suspend or lose audio after its tab is backgrounded.
- Start a level, presentation or profile question; verify the **Pause** button above the touch controls and Escape open the overlay, Settings returns to the same screen, and Continue resumes play.
- Open the pause menu's feedback form, tap the message field to open the mobile keyboard, switch between **Bug** and **Idea or suggestion**, and check that the instructions change with the category. Send a suggestion about a concept or mechanic using at least eight characters and confirm that pause returns with the success message. Check that the level displayed before sending matches the current challenge. A message sent from itch.io is delivered to our server; the feedback file excludes the player's name, city and email.
- Open **About** from pause. Check that the SeriousDesign wordmark and 2026 fit in portrait, that tapping the wordmark opens seriousdesign.net in a new tab, and that Back returns to pause.
- On a short phone screen, check that challenge answers wrap inside the screen and that the first choices appear without scrolling. Pause during the name or city question and check that the field disappears and returns with its text after Continue.
- In the perspectives and voting challenges, scroll on a short screen with a finger or the mouse wheel. In the vote, check that Vote stays visible while listening to a long testimony. In the perspectives and virtues challenges, check that selecting an option displays its status in words.
- Open the Journal from the route map after unlocking it. The selected concept appears before the list on a narrow screen. Scroll to the list, choose another concept, and verify that its definition is shown.
- In the profile question, tap the native HTML field to open the mobile keyboard, type a name, then confirm with Enter and with the button on a second run.
- On a phone, rotate to landscape and check that the game is covered by a rotate-back-to-portrait prompt; rotate upright and verify the current screen resumes. Open the name/city and feedback fields and confirm that the keyboard does not trigger the rotation prompt or hide the active field.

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

The same build is served at https://paradigm-shift.seriousdesign.net, to test on phones without itch.io. Build and deploy it with:

```bash
SHARE_URL=https://paradigm-shift.seriousdesign.net make web
make deploy   # rsync to vps-daniel:/var/www/sites/paradigm-shift/public, keeping the previous version in public.previous
```

The deployed PHP receiver writes newline-delimited JSON to `/var/www/sites/paradigm-shift/var/feedback/entries.ndjson`, outside the public directory. `make deploy` creates `var/feedback` as `daniel:webdev` with setgid and group-write permissions before uploading. Run `~/bin/sites-perms audit paradigm-shift` as `daniel` after deployment.

To roll back, on the server: `mv public public.bad && mv public.previous public`. The Apache vhost (`/etc/apache2/sites-available/paradigm-shift.seriousdesign.net.conf`) serves `.wasm` as `application/wasm`, compresses it (about 30 MB raw, 8 MB sent) and caches the hashed `.js` and `.wasm` for a year while `index.html` is always revalidated, so a new deploy shows up on the next reload. Add `?dev=1` to the address to turn on development mode on a phone, `?dev=0` to turn it off.

## 4. After submitting

Record the version, the itch.io address and the validation results in `CHANGELOG.md`, tag the submitted commit as `v0.2.0` (annotated), and push only when you decide to.
