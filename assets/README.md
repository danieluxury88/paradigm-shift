# Assets

Files the game embeds at build time. Most of the game's pictures and all of its sounds are generated in code (`src/draw.rs`, `src/synth.rs`); this folder holds only what comes from files.

Last verified: 2026-11-30

## Layout

```text
assets/
├── README.md          this guide
├── CREDITS.md         every file that is not ours: author, source, license
├── fonts/             interface and brand fonts, with their OFL licenses
└── third-party/
    └── <pack>/        one folder per pack: only the files the game uses,
        ├── License.txt   plus the pack's own license file
        └── *.png
```

Our own art and audio, when it arrives as files, goes in `assets/art/` and `assets/audio/` and falls under the "all rights reserved" part of [LICENSE](../LICENSE). Third-party files keep their own license.

## Adding a third-party file

1. Check the license allows use in a game we publish and possibly sell. CC0 is the simplest; anything that requires attribution needs its line in `CREDITS.md`.
2. Copy only the files the game uses into `assets/third-party/<pack>/`, with the pack's license file next to them. Keep them small: they are embedded in the web build, which every player downloads. Shrink large pictures before adding them.
3. Add a line to [CREDITS.md](CREDITS.md): file, author, source address, license.
4. Embed it in `src/external.rs` (`include_bytes!` in the right table). `art::build_bank` uses it in place of the painted picture; nothing else changes.
5. Run `make check`: a test decodes every embedded picture.

Files are embedded rather than loaded at runtime so the web build stays a single `.wasm` with no asset folder, and works the same from itch.io, our server and a native build.
