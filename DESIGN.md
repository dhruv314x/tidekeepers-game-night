# Tidekeepers — prototype notes

## Architecture and match state

The prototype is a self-contained HTML5 Canvas scene and DOM overlay in `index.html`. Rendering is a deterministic view of one shared `S` match state; the animation loop advances the simulation, while pointer and debug events issue actions against that same state. Pointer coordinates and simulation entities use a fixed 1000 × 650 shore plane; only canvas drawing scales to the display size. The HTML controls are created once and updated without replacing their DOM nodes during animation.

The match clock is scaled by the selected debug speed and clamped to 480 seconds:

| State | Match time | Shore behavior |
|---|---:|---|
| Low Ebb | 0:00–3:00 | Tide advances from 8% to 42%; wave interval 28 sec |
| Swelling Surf | 3:00–6:00 | Tide advances from 42% to 77%; interval 17 sec |
| Golden Surge | 6:00–8:00 | Tide advances from 77% to 100%; interval 10 sec |
| Rescue goal | 56 delivered | Success ends the match early and safely returns remaining hatchlings to the nest |
| High tide | 8:00 | Match ends; undelivered hatchlings are safely gathered back at the nest |

The light clock and sky share the eight-minute match clock: Daylight (0:00–3:00), Golden Hour (3:00–6:00), Sunset (6:00–7:30), and Blue Hour (7:30–8:00). The sun sets across the horizon, the palette cools gradually, and stars and a moon emerge in Blue Hour; the HUD shows the phase, remaining light, and high-tide countdown. The buildable boundary is derived from the same tide function as the painted shoreline. It moves inland from y=590 to y=445 over the match. Each wave first paints a 4.5-second lane warning, then travels up the shore and applies structure erosion only as its front crosses that lane; it can also wash away exposed gathering patches and briefly slow exposed hatchlings. Lanterns and anchors shelter nearby sand; shell walls reduce crossing erosion and turn the wave away from their lane; nearby fortresses reduce erosion to surrounding structures. Wind gust events can weaken nearby channels. Seagulls cross the sand, peck channels once per pass, and briefly distract a hatchling; lantern radii guide turtles and deter gull behavior by creating protected paths.

Seven hatchlings begin at the upper nest; new pairs emerge every 24 seconds in Low Ebb, 18 seconds in Swelling Surf, and 12 seconds in Golden Surge. Turtles use breadth-first grid routing through open shore cells toward the lowest safe row and then make a final ocean approach, treating Sand-Fortresses and Shell-Walls as blocked cells. Routes refresh after construction changes and as the waterline advances; Driftwood Channels remain walkable and speed hatchlings along them. A channel tile locally increases their speed by 65%, a lantern dome by 18%, and tapping a turtle gives a small one-time speed nudge. The match succeeds at 56 rescues (about three quarters of the expected brood) and ends immediately; otherwise it ends at 8:00 with a clear retreat result and all remaining hatchlings safely returned to the nest. There is no combat, weapon, or damage to animals.

This prototype supports up to four players on one shared screen: simultaneous touch pointers receive distinct guardian cursors while resources, plans, pings, and the map are shared. The guardian cards switch the active role for single-pointer play. This is local shared-screen play, not online or cross-device networking. Pings are timestamped visual rings placed on a shared tile. The deterministic LCG seed drives patch locations, initial hatchling spacing, and hazard variation; “New shore” starts a new seed.

## Guardian roles

| Guardian | Specialty | Prototype expression |
|---|---|---|
| Coralie · Tide-Mason | Pearl Sand-Shovel and Amber Bubble-Lantern | Sand-Fortresses and Shell-Walls build in half the usual time (2 sec for fortresses, 1.5 sec for walls); lanterns and anchors shelter sand |
| Finn · Drift-Wright | Cedar Sand-Shovel and Seafoam Bubble-Lantern | Driftwood Channels guide turtles faster; lanterns illuminate nearby weak structure joints |
| Mira · Dune-Weaver | Coral Sand-Shovel and Starlight Bubble-Lantern | Gathers three units from a patch per tap and places a wider 106 px guidance/deterrence dome |
| Coralie · guest slot | Shares the Tide-Mason kit | Fourth local cursor enables four-player co-op while keeping the three requested archetypes |

## Tuning values

Resource costs are ordered Sea Glass / Driftwood / Starlight Sand.

| Plan | Cost | Build time | Starting durability | Notes |
|---|---:|---:|---:|---|
| Sand-Fortress | 7 / 2 / 4 | 4 sec (2 sec Coralie) | 100 | Reduces nearby structure erosion to 65%; shelters turtles within 64 px |
| Shell-Wall | 3 / 5 / 2 | 3 sec (1.5 sec Coralie) | 68 | Reduces a crossing wave to 42% erosion, then narrows and redirects its lane once |
| Driftwood Channel | 1 / 6 / 2 | 3.5 sec | 44 | +65% hatchling movement within one tile |
| Bubble-Lantern | 0 / 0 / 4 | instant | n/a | 82 px radius; Mira’s dome is 106 px |
| Upgrade | 0 / 2 / 1 | instant | +32 wall, +45 other | Restores 45% of upgraded maximum; cap level 3 |

Each plan appears as a translucent scaffold while its build timer runs; unfinished plans cannot be upgraded. A route check rejects placements that would close the only turtle route; players can recycle a placed plan for half of its original materials. Each wave begins with a 4.5-second marked lane warning and 0.8–1.2 speed variance around 58 / 88 / 124 px/sec for the three phases. Exposed structures take 14 HP in early/middle surf and 25 HP in Golden Surge per crossing; nearby lanterns reduce this to 45%, walls then multiply by 42%. Resource patches have 3–6 gather units and wash out probabilistically when a wave crosses. Hatchlings start at 24–29 px/sec. Wind gusts recur every 46–56 seconds (43 seconds in Golden Surge), can remove 8 channel HP, and are patchable by clicking a structure to upgrade it. Gulls enter every 52 seconds (34 seconds in Golden Surge), cross at 27 px/sec, and may distract nearby hatchlings.

## Controls and quick debug

- Tap a resource patch to add its units to the pooled supplies. Select a plan, then tap a clear tile to place it. Tap a structure to reinforce it. Tap a turtle to nudge it along.
- Choose a guardian card to switch the active local cursor and role bonus. Join/leave adjusts the visible roster. “Blueprint ping” marks a tile for everyone.
- The main Pause button stops the match. Debug controls offer 1×/2×/4× speed, +60 sec, Wave, Seagull, and New shore to exercise the event loop directly. Keyboard shortcuts: Space pauses, 1–3 select plans, W spawns surf, G spawns a gull, and + advances 60 seconds.
- Open `index.html` in a modern browser; it has no build tools or dependencies. A network connection is only used for optional Google Fonts; system fonts remain as fallback.

## Shore School tutorial

The first visit opens on a paused welcome card so the match clock does not run underneath onboarding. Start the five-step lesson to select a guardian, gather a resource, build a Driftwood Channel, add a Shell-Wall and Bubble-Lantern, then place a shared blueprint ping. Each interaction advances the lesson and updates its instruction; the relevant guardian, build plan, lantern, or ping control receives a temporary highlight. Players can pause or skip the lesson at any time, and a completion card offers continued play or a replay. The lesson uses the same simulation actions as the normal match rather than a separate tutorial sandbox.

## Updated visual direction

The canvas keeps its 1000 × 650 simulation coordinates while painting additional sunset atmosphere: a glowing sun and rays, cloudbanks, distant headland and palms, a layered nest dune, sand flecks and grass, reflective teal water, foam lines, and glinting resource gifts. Shore plans cast sand shadows and use warmer layered shell/wood forms; hatchlings have shell seams, animated bob, flippers, and eye highlights. UI cards use a warm premium shoreline palette, and a separate rescue counter keeps the match goal visible without placing labels in the world art.

## Production path

For online play, keep the match clock, seed, hazard events, resource pool, and tile placements authoritative on a host/server. Replicate sequenced player actions (guardian selection, gather, placement, upgrade, lantern, ping) instead of sending cursor animation frames. Use a seed plus event log for deterministic replays, and resolve shoreline collision and pathfinding on the same fixed simulation tick for every client. Replace the placeholder vector scene with layered beach art and authored turtle animations while preserving the canvas/world coordinate API.
