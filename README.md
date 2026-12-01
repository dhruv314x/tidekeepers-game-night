# Tidekeepers

A small co-op beach stewardship game for **Game On Night: Imagine the Impossible**. Help hatchling turtles reach the ocean before high tide using shared supplies, safe paths, and gentle shore protection. No weapons or combat.

**Play:** [Tidekeepers on GitHub Pages](https://dhruv314x.github.io/tidekeepers-game-night/)

## Play

- Press **Start the lesson** to learn the controls, or **Jump in**.
- Tap a glowing patch to gather Sea Glass, Driftwood, or Starlight Sand into the shared pool.
- Choose **Anchor**, **Shell**, or **Channel** in the bottom bar, then tap a dry tile to build. Tap an existing plan to reinforce it.
- Choose **Glow**, then tap sand to place a Bubble-Lantern. Choose **Ping** in the top bar, then mark any tile to signal your team.
- Select Coralie, Finn, or Mira for their role bonus. The keeper count button cycles up to four local keepers; simultaneous touches get separate colored cursors and pings.
- Rescue 56 hatchlings for an early win. At 8:00, high tide safely ends the match.

The top debug bar includes speed cycling, +60 seconds, wave, gull, ping, and pause controls. Keyboard shortcuts: Space pause, W wave, G gull, P ping, and 1–3 select a build plan.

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

## Project notes

See [DESIGN.md](DESIGN.md) for state flow, tuning, deterministic seeds, and the co-op model.
