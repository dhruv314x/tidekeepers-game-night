# Tidekeepers

A cozy cooperative shore game for **Game On Night: Imagine the Impossible**. Rescue baby turtles before the three-minute tide by collecting shells, laying a path, and repairing it after waves. No weapons or combat.

**Play:** [Tidekeepers on GitHub Pages](https://dhruv314x.github.io/tidekeepers-game-night/)

## How to play

1. Tap the glowing golden shell patches to collect shells.
2. Tap **Build Path**, then tap dry sand between the nest and water.
3. A wave highlights damaged paths. Tap the glowing tile to repair it for one shell.
4. Keep hatchlings moving. Waves show where they will hit and can push turtles back or wear down your path.

You begin with one shell; gathering is needed before your first path tile. Rescue 12 turtles to win. If high tide arrives first, the round ends and all remaining turtles return safely to the nest. Each round lasts three minutes, with calm, rising surf, and high tide phases. Up to four local players can share the same screen and shell pool.

Open **Tools** to add up to four local players, change game speed, skip 30 seconds, or trigger a test wave. Turn your phone sideways for the full shore view.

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

Then open `http://localhost:8000`. GitHub Pages serves the prebuilt WebAssembly game from the repository root. The interface uses the bundled Atkinson Hyperlegible font to keep labels readable on mobile.
