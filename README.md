# Tidekeepers

A mobile shared-screen co-op beach-defense prototype for **Game On Night: Imagine the Impossible**. Guide hatchling sea turtles to the ocean by building a safer shore. No weapons or combat.

## Run it

Open [`index.html`](index.html) in a modern browser. No install or build step is needed.

## Play

- Follow **Shore School** for a guided introduction to choosing a guardian, gathering, building, protecting the path, and placing co-op pings. The match waits on the welcome card until you start the lesson or jump into the shore.
- Gather Sea Glass, Driftwood, and Starlight Sand from patches on the beach.
- Select a shore plan, then tap a tile to build. Tap an existing structure with no plan selected to reinforce it.
- Switch guardians, add up to four local keepers, and place shared blueprint pings. Simultaneous touch pointers work on one screen; online play is not implemented.
- Watch the shore move from Daylight through Golden Hour and Sunset into Blue Hour; the HUD shows the remaining time until high tide.
- Rescue 56 hatchlings to win early. If high tide arrives first, remaining turtles return safely to the nest.
- Waves show a 4.5-second impact-lane warning; Shell-Walls can redirect them, while Fortresses shelter nearby plans. Bad structures can be recycled for half their materials, and placements that close the only hatchling route are rejected.
- Use the debug controls to pause, accelerate the match, skip a minute, or spawn waves and gulls.

## Design notes

See [`DESIGN.md`](DESIGN.md) for the state machine, phase timings, tuning, and co-op architecture.
