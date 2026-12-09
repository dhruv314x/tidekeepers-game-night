# Tidekeepers — compact gameplay design

## Loop

The round is about one visible goal: guide 12 hatchlings to the ocean before high tide at 3:00. Players gather golden shell patches, spend shells to lay driftwood path tiles, and tap worn tiles to repair them. A successful rescue gets a splash; a wave warns its impact lane before rolling toward the nest. Waves can delay turtles and wear down paths. The shore reports what was hit so players know what to repair.

The first round starts with five hatchlings and one shell, so players need to collect before placing the first path. A short two-action lesson asks the player to gather shells and place a path themselves. It highlights a shell patch, previews a route to the ocean, and pauses match time until the path is placed. Skip starts play immediately. During placement, a translucent tile follows the pointer. After a wave, a damaged path pulses coral and the instruction strip names the repair cost; tapping the tile repairs it directly even when the build tool was selected.

## Match tuning

- Match length: 180 seconds. Calm Shore: 0–60s; Rising Surf: 60–120s; High Tide: 120–180s.
- Tide rises from 8% to 100% over the round. Its beach line moves from y=590 to y=445. High tide ends the round; remaining turtles are safe.
- Rescue target: 12 hatchlings. Five start at the nest; pairs emerge every 24 / 18 / 12 seconds by phase. Hatchlings walk at 25–30 px/sec and gain 65% speed near a path tile.
- Shell patches yield 2 shells per tap. A path tile costs 3 shells, takes 3.5 seconds to form, and starts at 44 HP. Tap a damaged tile with one shell to restore 20 HP.
- Wave cadence is 22 / 15 / 9 seconds and speed is 58 / 88 / 124 px/sec by phase. A 4.5-second glowing lane marks impact. Wave power rises from 14 to 25; exposed hatchlings are delayed and exposed paths lose durability.
- No gull or dune-gust spawners run in this simplified mode. There is one build choice and one shared resource.

## Runtime and state

`src/main.rs` owns simulation, input, and drawing in Macroquad. `Game` holds the match clock, shell pool, path tiles, hatchlings, waves, and tutorial state. `Game::click` handles gathering, path placement, repair, pause, and debug controls. `Game::update` advances tide phases, wave warnings and impacts, path wear, turtle steering, and rescue resolution. Hatchlings use grid-based shortest-path routing and placement is rejected if it closes a live route.

A small LCG seed varies shell patch positions, wave lanes, hatchling positions, and wave speed. Starting a new shore advances the seed. The game remains local shared-screen play; it does not provide internet multiplayer.

## Controls

Tap a shell patch to gather. Tap **Build Path**, then tap a dry grid tile. Tap a highlighted path to repair it. The **Tools** drawer changes the local player count from one to four. **Tools** reveals speed, +30 seconds, and test-wave controls. Pause is always available. Keyboard: Space pauses; W spawns a test wave.

## Build and deploy

Build with `cargo build --release --target wasm32-unknown-unknown`, copy the resulting WASM into the repository root, and deploy the branch with GitHub Pages. `index.html`, `mq_js_bundle.js`, and `tidekeepers.wasm` must be served together over HTTP(S).
