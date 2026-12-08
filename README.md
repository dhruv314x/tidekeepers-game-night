# Tidekeepers

A small co-op beach stewardship game for **Game On Night: Imagine the Impossible**. Help hatchling turtles reach the ocean before high tide using shared supplies, safe paths, and gentle shore protection. No weapons or combat.

**Play:** [Tidekeepers on GitHub Pages](https://dhruv314x.github.io/tidekeepers-game-night/)

## Play

- Press **Try the quick tutorial** for three basics—choose a keeper, gather once, and place a path—or **Skip · play now** to start immediately. Skip is also available during the tutorial.
- Tap a glowing patch to gather Sea Glass, Driftwood, or Starlight Sand into the shared pool.
- Choose **Anchor**, **Shell**, **Path**, **Cover**, or **Beacon** in the bottom bar, then tap a dry tile to build. The info strip shows each plan cost and role; tap an existing plan to reinforce it.
- Choose **Glow**, then tap sand to place a Bubble-Lantern. Choose **Ping** in the top bar, then mark any tile to signal your team. Tap **Q Ability**, then choose a target tile to use your keeper’s cooldown skill.
- Select Coralie, Finn, or Mira for their role bonus and keeper ability: Coralie repairs and braces nearby plans, Finn calls an earlier surf forecast, and Mira shoos gulls while rallying hatchlings. The keeper count button cycles up to four local keepers; simultaneous touches get separate colored cursors and pings.
- Rescue 56 hatchlings for an early win. At 8:00, high tide safely ends the match.

Ping, keeper ability, and pause stay in the compact top bar. Open **Tools** for speed cycling, +60 seconds, and quick wave/gull spawns. Keyboard shortcuts: Space pause, W wave, G gull, P ping, Q ability, and 1–3 select a build plan. Turn a phone sideways for the full landscape shore view.

This is local shared-screen co-op; online networking is not included.

## Build from Rust

Requires Rust and the WebAssembly target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/tidekeepers.wasm ./tidekeepers.wasm
```

Serve the repository over HTTP (WebAssembly does not run from `file://`):

```sh
python3 -m http.server 8000
```

Then open `http://localhost:8000`. The browser shell and Macroquad loader are included; gameplay and rendering are Rust.

The HUD uses the bundled Atkinson Hyperlegible typeface at a high-resolution glyph scale to keep small labels readable on mobile screens. The font is distributed under the SIL Open Font License; see [`assets/fonts/OFL.txt`](assets/fonts/OFL.txt).

On high-density screens the WebAssembly canvas requests a Retina-scale framebuffer for sharper text. Portrait phones show the shore art as a full-screen backdrop around the landscape playfield; tap **Full shore view** to request fullscreen landscape where the browser supports orientation locking, or turn the phone sideways when prompted.

## Project notes

See [DESIGN.md](DESIGN.md) for state flow, tuning, deterministic seeds, and the co-op model.
