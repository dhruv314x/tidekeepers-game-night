# Tidekeepers — Rust/WASM prototype notes

## Runtime architecture

`src/main.rs` owns the whole simulation and drawing loop in a single Macroquad application. `Game` is the authoritative local state: match clock, resources, keepers, construction, hatchlings, surf, gulls, tutorial, and shared pings. Input is reduced to `Game::click` actions; `Game::update` advances the match; render code reads state without replacing gameplay data.

## Visual direction

The shore is rendered from a painted sunset background in `assets/tidekeepers-beach.png`; the moving waterline, foam, placements, gifts, hatchlings, and co-op pings remain live world layers. Daylight phases tint the sky while keeping the playable sand easy to read. Placement cells appear only while a build plan or lantern is selected. The HUD keeps the tide clock, shared supplies, and rescue progress together, with debug shortcuts tucked into the Tools drawer.

`index.html` is the tiny canvas and loading shell. Its animated shore card stays visible until the game canvas is initialized. `mq_js_bundle.js` is Macroquad's browser/WASM bridge. No game rules or drawing logic live in JavaScript. GitHub Pages serves the prebuilt `tidekeepers.wasm` from the repository root.

### State flow

- **Welcome**: tutorial or jump-in choice; the match clock is stopped.
- **Live match**: Low Ebb (0:00–3:00), Swelling Surf (3:00–6:00), then Golden Surge (6:00–8:00). Tide, hatchling brood, wave cadence, and wave speed read from the same phase clock.
- **Paused**: stops the simulation while preserving the shore.
- **Resolved**: 56 rescues wins early; at 8:00 the tide ends the match and remaining turtles return safely in the fiction.
- **New shore**: resets state with a new deterministic LCG seed, changing resource placement and event variation.

Time advances from frame delta multiplied by the debug speed (1× / 2× / 4×), clamped at 8:00. The tide begins at 8%, rises to 42% and 77% at phase boundaries, then reaches 100%. The shoreline moves from y=578 to y=445. The same boundary constrains construction and determines when a hatchling is rescued.

### Hatchlings and hazards

Hatchlings use seeded, grid-based shortest-path routing around blocking Fortresses and Shell-Walls, with navigation refreshes after construction and as the waterline moves. Channels reduce path cost and increase movement speed by 65%; Bubble-Lantern light adds 18%. Placements that close a live route are rejected and refunded. A wave crossing their lane briefly stuns exposed hatchlings and nudges them shoreward. They are never harmed.

A wave starts with a 4.5-second glowing impact lane, then advances toward the nest. The lane pulses with bright edges and the HUD switches from the next-surf timer to an impact countdown. The advancing surf has a smoother animated aqua body, rolling crest, and moving foam. Crossing structures lose durability; lanterns reduce erosion to 45%, a nearby Fortress reduces it to 65%, and Shell-Walls multiply crossing damage by 42%. A Shell-Wall that redirects a wave earns the team 1 Starlight Sand. When surf passes, the team gets a plain-language report of redirected waves, worn plans, or hatchlings pushed back. Surf cadence is 22 / 15 / 9 seconds and travel speed is 58 / 88 / 124 px/sec by phase, with seeded speed variance. Gusts are visible moving sand fronts that push resource gifts and can weaken nearby channels. Gulls cross the beach with a white body, hooked beak, split tail, and flapping wings; they peck at channels. Canopies and lantern domes shoo them away without harming animals. Tide Beacons extend the surf warning window, and Shell-Walls visibly turn the impact lane.

Resource patches, wave positions/variation, gull entry sides, hatchling spawn positions, and the initial seed use a small LCG. A new shore advances the seed, so the same build and rescue choices can be replayed on a changed map. Hatchlings have four independently paddling flippers and bob as they move toward the sea.

### Shared-screen co-op

Up to four players use the same world, pool, and structures. Mouse and touch map to a single shore coordinate plane; touch IDs keep player cursors and choices stable while shared ping rings communicate plans. Each touch player has an independent guardian, build selection, lantern/ping mode, and 36-match-second ability cooldown, so one can run Coralie's repairs while another forecasts surf as Finn or guides hatchlings as Mira. Structures and the resource pool remain team-wide. This is same-device co-op, not online multiplayer or cross-device synchronization.

## Tuning

| Plan | Cost (Glass / Wood / Sand) | Build time | Starting durability | Effect |
|---|---:|---:|---:|---|
| Sand-Fortress (Anchor) | 7 / 2 / 4 | 4 sec; Coralie builds twice as fast | 100 HP | Reduces nearby structure erosion to 65% |
| Shell-Wall | 3 / 5 / 2 | 3 sec; Coralie builds twice as fast | 68 HP | Crossing wave damage is multiplied by 42% |
| Driftwood Channel | 1 / 6 / 2 | 3.5 sec | 44 HP | Hatchlings move 65% faster nearby |
| Shell-Canopy | 4 / 3 / 3 | 3 sec; Mira builds twice as fast | 76 HP | Keeps gulls away in a 78 px radius |
| Tide-Beacon | 5 / 1 / 3 | 4 sec; Finn builds twice as fast | 58 HP | Extends surf warning from 4.5 to 7.5 sec |
| Bubble-Lantern | 0 / 0 / 4 | Instant | — | Erosion shield; Mira's guidance dome is wider |
| Reinforce | 0 / 2 / 1 | Instant | +32 max HP | Tap a finished shore plan; up to 3 levels |

Starting shared pool: 10 Glass / 10 Wood / 6 Starlight Sand. That covers one early plan; teams gather another gift before committing to a second structure. Gathering gives 2 units per tap, or 3 as Mira. Rescue splashes celebrate each safe landing; every five consecutive rescues add 1 Starlight Sand. Seven hatchlings start at the nest; pairs emerge every 24 / 18 / 12 seconds by phase. The rescue target is 56.

## Tutorial and controls

The opening card offers an automatic shore demo or immediate play. The demo performs gathering, channel and shell-wall placement, and surf defense while explaining Gifts, Driftwood Channels, Shell-Walls, Waves, Tide, and safe rescues. It waits for an actual hatchling rescue before presenting the successful ending; otherwise it continues briefly and tells the player to take over. The glossary card then starts a fresh match at 0:00. Guardian-specific instruction text explains each role's ability and build advantage. A portrait prompt offers fullscreen landscape or portrait continuation, and the bottom touch targets have been enlarged. The match does not require tutorial actions. Debug bar: speed, +60 seconds, spawn wave, spawn gull, ping, pause. Keyboard: Space pause, W wave, G gull, P ping, Q keeper ability, 1–3 plan selection. Touch and mouse share the same controls.

## Build and deploy

Build with `cargo build --release --target wasm32-unknown-unknown`, copy the resulting WASM into the repo root, and deploy the branch with GitHub Pages. `index.html`, `mq_js_bundle.js`, and `tidekeepers.wasm` must be served together over HTTP(S).
