use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;
use std::collections::HashSet;

const W: f32 = 1000.0;
const H: f32 = 650.0;
const GRID: f32 = 48.0;
const GRID_COLS: usize = 20;
const GRID_ROWS: usize = 7;
const GRID_LEFT: f32 = 20.0;
const GRID_TOP: f32 = 236.0;
const MATCH_LENGTH: f32 = 180.0;
const GOAL: u32 = 12;

fn conf() -> Conf {
    Conf {
        window_title: "Tidekeepers · Keep the shore together".into(),
        window_width: 1000,
        window_height: 650,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Plan {
    Path,
    Breakwater,
}

impl Plan {
    fn cost(self) -> u32 {
        match self {
            Self::Path => 3,
            Self::Breakwater => 4,
        }
    }
    fn max_hp(self) -> f32 {
        match self {
            Self::Path => 48.0,
            Self::Breakwater => 76.0,
        }
    }
    fn build_time(self) -> f32 {
        match self {
            Self::Path => 2.2,
            Self::Breakwater => 2.6,
        }
    }
}

#[derive(Clone)]
struct Build {
    x: f32,
    y: f32,
    plan: Plan,
    hp: f32,
    max: f32,
    build: f32,
    build_total: f32,
    flash: f32,
}

#[derive(Clone)]
struct Turtle {
    x: f32,
    y: f32,
    speed: f32,
    nudge: f32,
    stun: f32,
    knockback_vy: f32,
    active: bool,
    rescuing: bool,
    swim_fade: f32,
    wiggle: f32,
    heading: f32,
    path: Vec<(f32, f32)>,
    path_at: usize,
    path_version: u32,
    track_timer: f32,
}

struct Wave {
    x: f32,
    y: f32,
    prev: f32,
    vx: f32,
    v: f32,
    width: f32,
    warn: f32,
    warn_total: f32,
    deflected: bool,
    stalled: u32,
    hit: HashSet<usize>,
}

struct RescueSplash {
    x: f32,
    y: f32,
    age: f32,
    big: bool,
}

struct Patch {
    x: f32,
    y: f32,
    qty: u32,
    bob: f32,
}

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    size: f32,
    tint: u32,
    gravity: f32,
}

struct FloatingText {
    x: f32,
    y: f32,
    text: String,
    age: f32,
    life: f32,
    tint: u32,
}

struct SandTrack {
    x: f32,
    y: f32,
    age: f32,
}

struct Sfx {
    collect: Sound,
    build: Sound,
    repair: Sound,
    splash: Sound,
    wave: Sound,
    win: Sound,
    muted: bool,
}

impl Sfx {
    async fn init() -> Self {
        let collect = load_sound_from_bytes(&synth_wav(0.18, |t| {
            let env = (1.0 - t / 0.18).powi(2);
            let f = if t < 0.07 { 660.0 } else { 880.0 };
            (t * f * std::f32::consts::TAU).sin() * 0.28 * env
        }))
        .await
        .expect("collect sfx");
        let build = load_sound_from_bytes(&synth_wav(0.14, |t| {
            let env = (1.0 - t / 0.14).powi(2);
            let f = 220.0 - t * 400.0;
            (t * f * std::f32::consts::TAU).sin() * 0.35 * env
        }))
        .await
        .expect("build sfx");
        let repair = load_sound_from_bytes(&synth_wav(0.22, |t| {
            let env = (1.0 - t / 0.22).powi(2);
            let f = if t < 0.09 { 523.25 } else { 783.99 };
            (t * f * std::f32::consts::TAU).sin() * 0.26 * env
        }))
        .await
        .expect("repair sfx");
        let splash = load_sound_from_bytes(&synth_wav(0.28, |t| {
            let env = (1.0 - t / 0.28).powi(2);
            let f = 523.25 + t * 540.0;
            (t * f * std::f32::consts::TAU).sin() * 0.26 * env
        }))
        .await
        .expect("splash sfx");
        let wave = load_sound_from_bytes(&synth_wav(0.32, |t| {
            let env = (1.0 - t / 0.32).powi(1);
            let rumble = (t * 95.0 * std::f32::consts::TAU).sin() * 0.24;
            let hiss = ((t * 1731.0).sin() * (t * 2917.0).cos()) * 0.12;
            (rumble + hiss) * env
        }))
        .await
        .expect("wave sfx");
        let win = load_sound_from_bytes(&synth_wav(0.55, |t| {
            let env = (1.0 - t / 0.55).powi(1);
            let f = if t < 0.13 {
                523.25
            } else if t < 0.26 {
                659.25
            } else if t < 0.39 {
                783.99
            } else {
                1046.5
            };
            (t * f * std::f32::consts::TAU).sin() * 0.28 * env
        }))
        .await
        .expect("win sfx");
        Self {
            collect,
            build,
            repair,
            splash,
            wave,
            win,
            muted: false,
        }
    }

    fn play(&self, sound: &Sound, volume: f32) {
        if self.muted {
            return;
        }
        play_sound(
            sound,
            PlaySoundParams {
                looped: false,
                volume,
            },
        );
    }
}

fn synth_wav(duration: f32, sample_fn: impl Fn(f32) -> f32) -> Vec<u8> {
    let sample_rate: u32 = 22050;
    let num_samples = (duration * sample_rate as f32) as usize;
    let data_len = (num_samples * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for i in 0..num_samples {
        let t = i as f32 / sample_rate as f32;
        let s = sample_fn(t).clamp(-1.0, 1.0);
        let pcm = (s * 32767.0) as i16;
        out.extend_from_slice(&pcm.to_le_bytes());
    }
    out
}

fn grid_cell(x: f32, y: f32) -> (usize, usize) {
    let c = (((x - GRID_LEFT) / GRID).floor() as isize).clamp(0, GRID_COLS as isize - 1) as usize;
    let r = (((y - GRID_TOP) / GRID).floor() as isize).clamp(0, GRID_ROWS as isize - 1) as usize;
    (c, r)
}

fn grid_center(c: usize, r: usize) -> (f32, f32) {
    (
        GRID_LEFT + (c as f32 + 0.5) * GRID,
        GRID_TOP + (r as f32 + 0.5) * GRID,
    )
}

struct Game {
    time: f32,
    running: bool,
    over: bool,
    won: bool,
    seed: u32,
    shells: u32,
    players: usize,
    selected: [Option<Plan>; 4],
    builds: Vec<Build>,
    turtles: Vec<Turtle>,
    waves: Vec<Wave>,
    splashes: Vec<RescueSplash>,
    patches: Vec<Patch>,
    particles: Vec<Particle>,
    popups: Vec<FloatingText>,
    tracks: Vec<SandTrack>,
    brood: f32,
    wave_clock: f32,
    wash_clock: f32,
    rescued: u32,
    toast: String,
    toast_time: f32,
    tutorial: bool,
    step: usize,
    speed: f32,
    paused: bool,
    debug_open: bool,
    cursors: Vec<Option<(f32, f32)>>,
    nav_version: u32,
    rescue_streak: u32,
    streak_timer: f32,
    shake: f32,
    last_touch_time: f64,
}

impl Game {
    fn new(seed: u32) -> Self {
        let mut g = Self {
            time: 0.0,
            running: false,
            over: false,
            won: false,
            seed,
            shells: 1,
            players: 1,
            selected: [None; 4],
            builds: vec![],
            turtles: vec![],
            waves: vec![],
            splashes: vec![],
            patches: vec![],
            particles: vec![],
            popups: vec![],
            tracks: vec![],
            brood: 0.0,
            wave_clock: 0.0,
            wash_clock: 0.0,
            rescued: 0,
            toast: String::new(),
            toast_time: 0.0,
            tutorial: true,
            step: 0,
            speed: 1.0,
            paused: false,
            debug_open: false,
            cursors: vec![None; 4],
            nav_version: 0,
            rescue_streak: 0,
            streak_timer: 0.0,
            shake: 0.0,
            last_touch_time: -10.0,
        };
        for _ in 0..5 {
            g.spawn_turtle();
        }
        for row in 0..3 {
            for col in 0..4 {
                let x = 110.0 + col as f32 * 235.0 + g.rand() * 58.0;
                let y = 268.0 + row as f32 * 82.0 + g.rand() * 20.0;
                let qty = 4 + (g.rand() * 3.0) as u32;
                let bob = g.rand() * std::f32::consts::TAU;
                g.patches.push(Patch { x, y, qty, bob });
            }
        }
        g
    }

    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16_777_216.0
    }

    fn toast(&mut self, s: &str) {
        if self.tutorial && self.running {
            self.toast_time = 0.0;
            return;
        }
        self.toast = s.into();
        self.toast_time = 2.4;
    }

    fn spawn_particles(&mut self, x: f32, y: f32, count: usize, tint: u32, speed: f32) {
        for _ in 0..count {
            let a = self.rand() * std::f32::consts::TAU;
            let sp = speed * (0.35 + self.rand() * 0.85);
            let life = 0.42 + self.rand() * 0.35;
            let size = 2.2 + self.rand() * 2.5;
            self.particles.push(Particle {
                x,
                y,
                vx: a.cos() * sp,
                vy: a.sin() * sp - 18.0,
                age: 0.0,
                life,
                size,
                tint,
                gravity: 65.0,
            });
        }
    }

    fn popup(&mut self, x: f32, y: f32, text: impl Into<String>, tint: u32) {
        self.popups.push(FloatingText {
            x,
            y,
            text: text.into(),
            age: 0.0,
            life: 1.05,
            tint,
        });
    }

    fn phase(&self) -> usize {
        if self.time < 60.0 {
            0
        } else if self.time < 120.0 {
            1
        } else {
            2
        }
    }

    fn tide(&self) -> f32 {
        let t = self.time;
        if t < 60.0 {
            0.08 + 0.34 * t / 60.0
        } else if t < 120.0 {
            0.42 + 0.35 * (t - 60.0) / 60.0
        } else {
            0.77 + 0.23 * (t - 120.0) / 60.0
        }
    }

    fn shore(&self) -> f32 {
        578.0 - self.tide() * 140.0
    }

    fn wave_period(&self) -> f32 {
        [20.0, 14.0, 9.0][self.phase()]
    }

    fn wave_speed(&self) -> f32 {
        [64.0, 92.0, 128.0][self.phase()]
    }

    fn spawn_turtle(&mut self) {
        let x = 445.0 + self.rand() * 110.0;
        let y = 236.0 + self.rand() * 24.0;
        let speed = 26.0 + self.rand() * 5.0;
        let wiggle = self.rand() * 6.0;
        self.turtles.push(Turtle {
            x,
            y,
            speed,
            nudge: 0.0,
            stun: 0.0,
            knockback_vy: 0.0,
            active: true,
            rescuing: false,
            swim_fade: 1.0,
            wiggle,
            heading: std::f32::consts::FRAC_PI_2,
            path: vec![],
            path_at: 0,
            path_version: 0,
            track_timer: 0.0,
        });
    }

    fn spawn_wave(&mut self, sfx: &Sfx) {
        let x = 160.0 + self.rand() * 680.0;
        let y = self.shore() + 20.0;
        let v = self.wave_speed() * (0.85 + self.rand() * 0.35);
        let width = [280.0, 360.0, 440.0][self.phase()];
        let warning = 4.2;
        self.waves.push(Wave {
            x,
            y,
            prev: y,
            vx: 0.0,
            v,
            width,
            warn: warning,
            warn_total: warning,
            deflected: false,
            stalled: 0,
            hit: HashSet::new(),
        });
        sfx.play(&sfx.wave, 0.25);
        self.toast("Surf building — watch the glowing lane!");
    }

    fn spawn_wash_patch(&mut self) {
        let max_y = (self.shore() - 28.0).max(290.0);
        let x = 90.0 + self.rand() * 820.0;
        let y = 265.0 + self.rand() * (max_y - 265.0).max(20.0);
        let bob = self.rand() * std::f32::consts::TAU;
        self.patches.push(Patch {
            x,
            y,
            qty: 4,
            bob,
        });
        self.spawn_particles(x, y, 8, 0xffe49c, 42.0);
    }

    fn route_for(&self, sx: f32, sy: f32) -> Vec<(f32, f32)> {
        let index = |c: usize, r: usize| r * GRID_COLS + c;
        let (sc, sr) = grid_cell(sx, sy);
        let start = index(sc, sr);
        let goal_row = (((self.shore() - GRID_TOP) / GRID).floor() as isize)
            .clamp(0, GRID_ROWS as isize - 1) as usize;
        let count = GRID_COLS * GRID_ROWS;
        let mut cost = vec![f32::INFINITY; count];
        let mut parent = vec![usize::MAX; count];
        let mut visited = vec![false; count];
        cost[start] = 0.0;

        for _ in 0..count {
            let mut current = usize::MAX;
            let mut best = f32::INFINITY;
            for n in 0..count {
                if !visited[n] && cost[n] < best {
                    current = n;
                    best = cost[n];
                }
            }
            if current == usize::MAX {
                break;
            }
            if current / GRID_COLS >= goal_row {
                let mut route = vec![grid_center(current % GRID_COLS, current / GRID_COLS)];
                let mut walk = current;
                while parent[walk] != usize::MAX {
                    walk = parent[walk];
                    route.push(grid_center(walk % GRID_COLS, walk / GRID_COLS));
                }
                route.reverse();
                return route;
            }
            visited[current] = true;
            let c = current % GRID_COLS;
            let r = current / GRID_COLS;
            let is_blocked = |cc: usize, rr: usize| -> bool {
                let (nx, ny) = grid_center(cc, rr);
                self.builds.iter().any(|b| {
                    b.plan == Plan::Breakwater && (b.x - nx).abs() < 22.0 && (b.y - ny).abs() < 22.0
                })
            };
            let dirs: [(isize, isize, f32); 8] = [
                (-1, 0, 1.0),
                (1, 0, 1.0),
                (0, -1, 1.0),
                (0, 1, 1.0),
                (-1, -1, 1.414),
                (1, -1, 1.414),
                (-1, 1, 1.414),
                (1, 1, 1.414),
            ];
            for (dc, dr, mult) in dirs {
                let nc = c as isize + dc;
                let nr = r as isize + dr;
                if nc < 0 || nc >= GRID_COLS as isize || nr < 0 || nr >= GRID_ROWS as isize {
                    continue;
                }
                let (nc, nr) = (nc as usize, nr as usize);
                let next = index(nc, nr);
                if visited[next] {
                    continue;
                }
                if is_blocked(nc, nr) && next != start {
                    continue;
                }
                // Prevent corner-cutting around breakwaters
                if dc != 0 && dr != 0 && (is_blocked(nc, r) || is_blocked(c, nr)) {
                    continue;
                }
                let (nx, ny) = grid_center(nc, nr);
                let on_path = self.builds.iter().any(|b| {
                    b.plan == Plan::Path
                        && b.build <= 0.0
                        && (b.x - nx).abs() < 22.0
                        && (b.y - ny).abs() < 22.0
                });
                let step = (if on_path { 0.34 } else { 1.0 }) * mult;
                if cost[next] > best + step {
                    cost[next] = best + step;
                    parent[next] = current;
                }
            }
        }
        vec![]
    }

    fn player_slot(&self, player: usize) -> usize {
        player.min(self.players.saturating_sub(1)).min(3)
    }

    fn lesson(&mut self, a: u32) {
        if !self.tutorial {
            return;
        }
        let sequence = [1, 2];
        let expect = sequence[self.step.min(sequence.len() - 1)];
        if a == expect {
            self.step += 1;
            if self.step >= sequence.len() {
                self.tutorial = false;
                self.toast("Nice! Keep laying paths & breakwaters to guide 12 turtles.");
            }
        }
    }

    fn click(&mut self, x: f32, y: f32, player: usize, sfx: &Sfx) {
        let slot = self.player_slot(player);
        if self.tutorial && !self.running {
            if hit(x, y, 385.0, 350.0, 230.0, 55.0) {
                self.running = true;
                self.tutorial = true;
                self.step = 0;
                sfx.play(&sfx.collect, 0.4);
                self.toast("Tap a glowing shell patch to collect shells.");
            } else if hit(x, y, 406.0, 417.0, 188.0, 38.0) {
                self.running = true;
                self.tutorial = false;
                sfx.play(&sfx.collect, 0.35);
            }
            return;
        }
        if self.over {
            if hit(x, y, 390.0, 366.0, 220.0, 54.0) {
                let muted = sfx.muted;
                let players = self.players;
                *self = Game::new(self.seed.wrapping_add(7919));
                self.tutorial = false;
                self.running = true;
                self.players = players;
                let _ = muted;
                sfx.play(&sfx.collect, 0.4);
            }
            return;
        }

        // Pause overlay buttons & guard
        if self.paused {
            if hit(x, y, 872.0, 16.0, 108.0, 42.0) || hit(x, y, 390.0, 298.0, 220.0, 48.0) {
                self.paused = false;
                self.toast("Back to the shore!");
            } else if hit(x, y, 390.0, 358.0, 220.0, 44.0) {
                let players = self.players;
                *self = Game::new(self.seed.wrapping_add(7919));
                self.tutorial = false;
                self.running = true;
                self.players = players;
                sfx.play(&sfx.collect, 0.4);
            }
            return;
        }

        // Top HUD buttons (Pause & Tools)
        if hit(x, y, 872.0, 16.0, 108.0, 42.0) {
            self.paused = true;
            self.toast("Shore paused.");
            return;
        }
        if !self.debug_open && hit(x, y, 12.0, 76.0, 104.0, 34.0) {
            self.debug_open = true;
            return;
        }
        if self.debug_open && hit(x, y, 12.0, 76.0, 720.0, 38.0) {
            if hit(x, y, 590.0, 76.0, 134.0, 36.0) {
                self.debug_open = false;
                return;
            }
            if hit(x, y, 12.0, 76.0, 148.0, 36.0) {
                self.speed = if self.speed == 1.0 {
                    2.0
                } else if self.speed == 2.0 {
                    4.0
                } else {
                    1.0
                };
                return;
            }
            if hit(x, y, 168.0, 76.0, 96.0, 36.0) {
                self.time = (self.time + 30.0).min(MATCH_LENGTH);
                return;
            }
            if hit(x, y, 272.0, 76.0, 86.0, 36.0) {
                self.spawn_wave(sfx);
                return;
            }
            if hit(x, y, 366.0, 76.0, 214.0, 36.0) {
                self.players = (self.players % 4) + 1;
                self.toast(&format!("{} local players share this shore", self.players));
                return;
            }
            return;
        }

        // Ignore clicks on top HUD bar
        if y < 74.0 {
            return;
        }

        // Bottom bar buttons
        if y >= 570.0 {
            if hit(x, y, 520.0, 578.0, 230.0, 62.0) {
                if self.selected[slot] == Some(Plan::Path) {
                    self.selected[slot] = None;
                    self.toast("Build mode cancelled.");
                } else if self.shells < Plan::Path.cost() {
                    self.toast(&format!(
                        "Collect {} more shell(s) for a Path.",
                        Plan::Path.cost() - self.shells
                    ));
                } else {
                    self.selected[slot] = Some(Plan::Path);
                    self.toast("Boardwalk selected — tap dry sand (tap again to cancel).");
                }
                return;
            }
            if hit(x, y, 760.0, 578.0, 226.0, 62.0) {
                if self.selected[slot] == Some(Plan::Breakwater) {
                    self.selected[slot] = None;
                    self.toast("Build mode cancelled.");
                } else if self.shells < Plan::Breakwater.cost() {
                    self.toast(&format!(
                        "Collect {} more shell(s) for a Breakwater.",
                        Plan::Breakwater.cost() - self.shells
                    ));
                } else {
                    self.selected[slot] = Some(Plan::Breakwater);
                    self.toast("Breakwater selected — blocks incoming waves!");
                }
                return;
            }
            return;
        }

        // 1. Collect shell patch
        if self.try_collect(x, y, sfx) {
            return;
        }

        // 2. Repair damaged build
        if let Some(b) = self
            .builds
            .iter_mut()
            .find(|b| (b.x - x).hypot(b.y - y) < 28.0 && b.hp < b.max)
        {
            if b.build > 0.0 {
                self.toast("Still building — give it a moment.");
            } else if self.shells >= 1 {
                self.shells -= 1;
                b.hp = (b.hp + 24.0).min(b.max);
                b.flash = 0.35;
                let bx = b.x;
                let by = b.y;
                self.spawn_particles(bx, by, 8, 0x8ef2c5, 52.0);
                self.popup(bx, by - 16.0, "+24 HP", 0x9cf7cf);
                sfx.play(&sfx.repair, 0.42);
                self.toast("Repaired! Ready for the next wave.");
            } else {
                self.toast("Need 1 shell to repair.");
            }
            return;
        }

        // 3. Place selected plan on unified grid
        if self.selected[slot].is_some() {
            self.try_place(x, y, slot, false, sfx);
            return;
        }

        // 4. Gentle nudge on a turtle
        if let Some(t) = self
            .turtles
            .iter_mut()
            .find(|t| t.active && !t.rescuing && (t.x - x).hypot(t.y - y) < 24.0)
        {
            t.nudge = 2.2;
            let tx = t.x;
            let ty = t.y;
            self.spawn_particles(tx, ty, 5, 0xa8f5d8, 36.0);
            self.popup(tx, ty - 14.0, "GO!", 0xb8fae0);
            sfx.play(&sfx.collect, 0.22);
        }
    }

    fn try_collect(&mut self, x: f32, y: f32, sfx: &Sfx) -> bool {
        if let Some(i) = self
            .patches
            .iter()
            .position(|p| p.qty > 0 && (p.x - x).hypot(p.y - y) < 28.0)
        {
            let take = self.patches[i].qty.min(2);
            let px = self.patches[i].x;
            let py = self.patches[i].y;
            self.patches[i].qty -= take;
            self.shells += take;
            self.spawn_particles(px, py, 10, 0xffe08a, 62.0);
            self.popup(px, py - 14.0, format!("+{}", take), 0xffe89e);
            sfx.play(&sfx.collect, 0.45);
            self.lesson(1);
            if self.shells >= Plan::Path.cost() && self.tutorial && self.step == 1 {
                self.toast("Shells ready! Tap Build Path below.");
            }
            return true;
        }
        false
    }

    fn try_place(&mut self, x: f32, y: f32, slot: usize, quiet: bool, sfx: &Sfx) -> bool {
        let Some(plan) = self.selected[slot] else {
            return false;
        };
        let max_y = (self.shore() - 10.0).min(568.0);
        if x < GRID_LEFT || x > GRID_LEFT + GRID_COLS as f32 * GRID || y < GRID_TOP || y > max_y {
            if !quiet {
                self.toast("Place on the highlighted dry sand.");
            }
            return false;
        }
        let (c, r) = grid_cell(x, y);
        let (bx, by) = grid_center(c, r);
        if by > max_y {
            if !quiet {
                self.toast("Too close to the water's edge!");
            }
            return false;
        }
        if self
            .builds
            .iter()
            .any(|b| (b.x - bx).hypot(b.y - by) < 30.0)
        {
            if !quiet {
                self.toast("That tile already has a build.");
            }
            return false;
        }
        let cost = plan.cost();
        if self.shells < cost {
            self.selected[slot] = None;
            if !quiet {
                self.toast("Collect more shells first.");
            }
            return false;
        }
        self.shells -= cost;
        let dur = plan.build_time();
        self.builds.push(Build {
            x: bx,
            y: by,
            plan,
            hp: plan.max_hp(),
            max: plan.max_hp(),
            build: dur,
            build_total: dur,
            flash: 0.3,
        });
        self.nav_version = self.nav_version.wrapping_add(1);
        if plan == Plan::Breakwater
            && self
                .turtles
                .iter()
                .any(|t| t.active && !t.rescuing && self.route_for(t.x, t.y).is_empty())
        {
            self.builds.pop();
            self.shells += cost;
            self.nav_version = self.nav_version.wrapping_add(1);
            if !quiet {
                self.toast("That would block the hatchlings' route!");
            }
            return false;
        }
        self.spawn_particles(bx, by, 10, 0xf6d59a, 48.0);
        self.popup(
            bx,
            by - 14.0,
            if plan == Plan::Path {
                "PATH"
            } else {
                "BREAKWATER"
            },
            0xfff0c2,
        );
        sfx.play(&sfx.build, 0.45);
        if self.shells < plan.cost() {
            self.selected[slot] = None;
        }
        if plan == Plan::Path {
            self.lesson(2);
        }
        true
    }

    fn drag(&mut self, x: f32, y: f32, player: usize, sfx: &Sfx) {
        if self.over || self.paused || !self.running || y < 74.0 || y >= 570.0 {
            return;
        }
        let slot = self.player_slot(player);
        if self.selected[slot].is_some() {
            self.try_place(x, y, slot, true, sfx);
        } else {
            self.try_collect(x, y, sfx);
        }
    }

    fn update(&mut self, dt: f32, sfx: &Sfx) {
        if self.toast_time > 0.0 {
            self.toast_time -= dt;
        }
        self.shake = (self.shake - dt * 1.8).max(0.0);

        for p in &mut self.particles {
            p.age += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += p.gravity * dt;
        }
        self.particles.retain(|p| p.age < p.life);

        for pop in &mut self.popups {
            pop.age += dt;
            pop.y -= 26.0 * dt;
        }
        self.popups.retain(|p| p.age < p.life);

        for tr in &mut self.tracks {
            tr.age += dt;
        }
        self.tracks.retain(|tr| tr.age < 3.6);

        if self.over || !self.running || self.paused || self.tutorial {
            return;
        }
        let d = dt * self.speed;
        for splash in &mut self.splashes {
            splash.age += d;
        }
        self.splashes.retain(|splash| splash.age < 0.95);

        self.time = (self.time + d).min(MATCH_LENGTH);
        self.streak_timer = (self.streak_timer - d).max(0.0);
        if self.streak_timer == 0.0 {
            self.rescue_streak = 0;
        }

        self.wave_clock += d;
        self.brood += d;
        self.wash_clock += d;

        if self.wave_clock >= self.wave_period() {
            self.wave_clock = 0.0;
            self.spawn_wave(sfx);
        }

        let brood = [24.0, 18.0, 12.0][self.phase()];
        if self.brood >= brood && self.time < MATCH_LENGTH {
            self.brood = 0.0;
            self.spawn_turtle();
            self.spawn_turtle();
        }

        // Keep shells available so players never softlock
        let active_patches = self.patches.iter().filter(|p| p.qty > 0).count();
        if (active_patches < 5 && self.wash_clock >= 5.0) || self.wash_clock >= 16.0 {
            self.wash_clock = 0.0;
            if active_patches < 11 {
                self.spawn_wash_patch();
            }
        }
        self.patches.retain(|p| p.qty > 0);

        for b in &mut self.builds {
            let was_building = b.build > 0.0;
            b.build = (b.build - d).max(0.0);
            b.flash = (b.flash - d).max(0.0);
            if was_building && b.build == 0.0 {
                b.flash = 0.35;
                self.nav_version = self.nav_version.wrapping_add(1);
            }
        }

        let wave_shore = self.shore();
        let phase = self.phase();
        let mut remove = vec![];
        let mut new_particles = vec![];
        let mut new_popups = vec![];
        let mut deflected_count = 0u32;
        let mut worn_count = 0usize;
        let mut stalled_count = 0u32;

        for (wi, w) in self.waves.iter_mut().enumerate() {
            if w.warn > 0.0 {
                w.warn = (w.warn - d).max(0.0);
                if w.warn == 0.0 {
                    w.y = wave_shore + 20.0;
                    w.prev = w.y;
                }
                continue;
            }
            w.prev = w.y;
            w.y -= w.v * d;
            if w.vx.abs() > 1.0 {
                w.x = (w.x + w.vx * d).clamp(w.width * 0.5, W - w.width * 0.5);
                w.vx *= (1.0 - d * 2.4).max(0.0);
            }
            let power = [14.0, 19.0, 25.0][phase];

            for (i, b) in self.builds.iter_mut().enumerate() {
                if w.hit.contains(&i)
                    || w.prev < b.y
                    || w.y > b.y
                    || (b.x - w.x).abs() > w.width * 0.5
                {
                    continue;
                }
                w.hit.insert(i);
                worn_count += 1;
                if b.plan == Plan::Breakwater {
                    w.deflected = true;
                    deflected_count += 1;
                    b.hp = (b.hp - power * 0.45).max(0.0);
                    b.flash = 0.35;
                    w.width = (w.width * 0.68).max(110.0);
                    let turn = if b.x <= w.x { 1.0 } else { -1.0 };
                    w.vx = turn * 155.0;
                    new_particles.push((b.x, b.y, 12, 0xb8fff3, 85.0));
                    new_popups.push((b.x, b.y - 16.0, "BLOCKED!".to_string(), 0xa6fff0));
                } else {
                    b.hp = (b.hp - power).max(0.0);
                    b.flash = 0.35;
                    new_particles.push((b.x, b.y, 6, 0xff9a82, 55.0));
                }
            }

            for t in &mut self.turtles {
                if t.active
                    && !t.rescuing
                    && w.prev >= t.y
                    && w.y <= t.y
                    && (t.x - w.x).abs() < w.width * 0.5
                {
                    t.stun = 0.85;
                    t.knockback_vy = -68.0;
                    t.path.clear();
                    w.stalled += 1;
                    stalled_count += 1;
                    new_particles.push((t.x, t.y, 6, 0xd8fff9, 50.0));
                }
            }

            if w.y < 210.0 {
                remove.push(wi);
            }
        }

        for (px, py, c, tint, sp) in new_particles {
            self.spawn_particles(px, py, c, tint, sp);
        }
        for (px, py, txt, tint) in new_popups {
            self.popup(px, py, txt, tint);
        }
        if deflected_count > 0 {
            self.shells += deflected_count;
            self.shake = (self.shake + 0.35).min(0.6);
            sfx.play(&sfx.build, 0.4);
        }
        if worn_count > 0 || stalled_count > 0 {
            self.shake = (self.shake + 0.2).min(0.5);
        }

        for i in remove.into_iter().rev() {
            self.waves.remove(i);
        }
        let prev_len = self.builds.len();
        self.builds.retain(|b| b.hp > 0.0);
        if self.builds.len() != prev_len {
            self.nav_version = self.nav_version.wrapping_add(1);
        }

        if deflected_count > 0 {
            self.toast(&format!("Breakwater turned the surf! +{} shell", deflected_count));
        } else if stalled_count > 0 && worn_count > 0 {
            self.toast("Wave hit! Tap glowing tiles (1 shell) to repair.");
        } else if worn_count > 0 {
            self.toast("Wave wore down a path — tap glowing tile to repair (1 shell).");
        }

        let safe_shore = self.shore();
        for i in 0..self.turtles.len() {
            if !self.turtles[i].active {
                continue;
            }
            if self.turtles[i].rescuing {
                let t = &mut self.turtles[i];
                t.wiggle += d * 7.5;
                t.y += t.speed * 1.6 * d;
                t.swim_fade = (t.swim_fade - d * 1.45).max(0.0);
                if t.swim_fade <= 0.0 {
                    t.active = false;
                }
                continue;
            }
            if self.turtles[i].knockback_vy.abs() > 1.0 {
                let t = &mut self.turtles[i];
                t.y = (t.y + t.knockback_vy * d).max(GRID_TOP + 8.0);
                t.knockback_vy *= (1.0 - d * 3.8).max(0.0);
            }
            if self.turtles[i].stun > 0.0 {
                self.turtles[i].stun = (self.turtles[i].stun - d).max(0.0);
                continue;
            }
            let needs_route =
                self.turtles[i].path.is_empty() || self.turtles[i].path_version != self.nav_version;
            if needs_route {
                let route = self.route_for(self.turtles[i].x, self.turtles[i].y);
                let t = &mut self.turtles[i];
                t.path = route;
                t.path_at = if t.path.len() >= 2 {
                    let (ax, ay) = t.path[0];
                    let (bx, by) = t.path[1];
                    let dot = (t.x - ax) * (bx - ax) + (t.y - ay) * (by - ay);
                    if dot > 0.0 { 1 } else { 0 }
                } else {
                    0
                };
                t.path_version = self.nav_version;
            }

            let mut rescued_now = None;
            let mut add_track = None;
            {
                let t = &mut self.turtles[i];
                t.wiggle += d * 4.5;
                t.nudge = (t.nudge - d).max(0.0);
                while t.path_at < t.path.len()
                    && (t.path[t.path_at].0 - t.x).hypot(t.path[t.path_at].1 - t.y) < 10.0
                {
                    t.path_at += 1;
                }
                let target = t
                    .path
                    .get(t.path_at)
                    .copied()
                    .unwrap_or((t.x + t.wiggle.sin() * 18.0, safe_shore + 48.0));

                let boost = self.builds.iter().any(|b| {
                    b.plan == Plan::Path && b.build <= 0.0 && (b.x - t.x).hypot(b.y - t.y) < 34.0
                });

                let dx = target.0 - t.x;
                let dy = target.1 - t.y;
                let l = (dx * dx + dy * dy).sqrt().max(1.0);
                let target_angle = dy.atan2(dx);
                let mut diff = target_angle - t.heading;
                while diff > std::f32::consts::PI {
                    diff -= std::f32::consts::TAU;
                }
                while diff < -std::f32::consts::PI {
                    diff += std::f32::consts::TAU;
                }
                t.heading += diff * (d * 7.0).min(1.0);

                let sp = t.speed
                    * if boost { 1.85 } else { 1.0 }
                    * if t.nudge > 0.0 { 1.35 } else { 1.0 };
                t.x += dx / l * sp * d;
                t.y += dy / l * sp * d;

                t.track_timer += d;
                if t.track_timer >= 0.42 {
                    t.track_timer = 0.0;
                    add_track = Some((t.x, t.y));
                }

                if t.y >= safe_shore + 12.0 {
                    t.rescuing = true;
                    t.swim_fade = 1.0;
                    rescued_now = Some((t.x, t.y));
                }
            }
            if let Some((tx, ty)) = add_track {
                self.tracks.push(SandTrack {
                    x: tx,
                    y: ty,
                    age: 0.0,
                });
            }
            if let Some((x, y)) = rescued_now {
                self.rescued += 1;
                self.rescue_streak += 1;
                self.streak_timer = 18.0;
                let is_chain = self.rescue_streak % 5 == 0;
                self.splashes.push(RescueSplash {
                    x,
                    y,
                    age: 0.0,
                    big: is_chain,
                });
                self.spawn_particles(x, y, 12, 0x9ef5e2, 75.0);
                if is_chain {
                    self.shells += 1;
                    self.popup(x, y - 20.0, "5 CHAIN! +1 SHELL", 0xffe696);
                    self.toast("5-turtle streak! +1 bonus shell.");
                } else {
                    self.popup(x, y - 16.0, "SAFE!", 0xb8fff0);
                }
                sfx.play(&sfx.splash, 0.45);
                if self.rescued >= GOAL {
                    self.over = true;
                    self.won = true;
                    self.running = false;
                    sfx.play(&sfx.win, 0.5);
                }
            }
        }
        if self.time >= MATCH_LENGTH {
            self.over = true;
            self.running = false;
            self.won = self.rescued >= GOAL;
            if self.won {
                sfx.play(&sfx.win, 0.5);
            }
        }
    }
}

fn hit(x: f32, y: f32, bx: f32, by: f32, bw: f32, bh: f32) -> bool {
    x >= bx && x <= bx + bw && y >= by && y <= by + bh
}

fn color(hex: u32, a: f32) -> Color {
    Color::new(
        ((hex >> 16) & 255) as f32 / 255.0,
        ((hex >> 8) & 255) as f32 / 255.0,
        (hex & 255) as f32 / 255.0,
        a,
    )
}

fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32, fill: Color) {
    let r = r.min(w * 0.5).min(h * 0.5);
    draw_rectangle(x + r, y, w - r * 2.0, h, fill);
    draw_rectangle(x, y + r, w, h - r * 2.0, fill);
    for (cx, cy) in [
        (x + r, y + r),
        (x + w - r, y + r),
        (x + r, y + h - r),
        (x + w - r, y + h - r),
    ] {
        draw_circle(cx, cy, r, fill);
    }
}

fn soft_panel(x: f32, y: f32, w: f32, h: f32, r: f32, fill: Color, edge: Color) {
    rounded_rect(x, y + 3.0, w, h, r, color(0x173a42, 0.22));
    rounded_rect(x, y, w, h, r, edge);
    rounded_rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0, (r - 1.0).max(0.0), fill);
}

fn ui_text(font: &Font, text: impl AsRef<str>, x: f32, y: f32, size: f32, tint: Color) {
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: (size.ceil() as u16).saturating_mul(2),
            font_scale: 0.5,
            font_scale_aspect: 1.0,
            color: tint,
            ..Default::default()
        },
    );
}

fn ui_text_centered(font: &Font, text: &str, cx: f32, cy: f32, size: f32, tint: Color) {
    let fs = (size.ceil() as u16).saturating_mul(2);
    let m = measure_text(text, Some(font), fs, 0.5);
    ui_text(
        font,
        text,
        cx - m.width * 0.5,
        cy + m.height * 0.34,
        size,
        tint,
    );
}

fn pill(font: &Font, x: f32, y: f32, w: f32, h: f32, s: &str, active: bool, hovered: bool) {
    let y = if hovered { y - 1.0 } else { y };
    let fill = if active {
        color(if hovered { 0xd86e58 } else { 0xc8614d }, 1.0)
    } else {
        color(if hovered { 0x1e6472 } else { 0x164e59 }, 0.94)
    };
    let edge = if active {
        color(0xffe0a8, 0.96)
    } else if hovered {
        color(0xffe2a8, 0.72)
    } else {
        color(0xc6e7d6, 0.36)
    };
    soft_panel(x, y, w, h, 11.0, fill, edge);
    let text_color = if active {
        color(0xfff8e2, 1.0)
    } else {
        color(0xe7f4e4, 1.0)
    };
    if active {
        let fs = (14.0_f32.ceil() as u16).saturating_mul(2);
        let m = measure_text(s, Some(font), fs, 0.5);
        let cx = x + w * 0.5;
        draw_circle(
            (cx - m.width * 0.5 - 11.0).max(x + 12.0),
            y + h * 0.5,
            3.5,
            color(0xffe0a1, 1.0),
        );
        ui_text_centered(font, s, cx + 5.0, y + h * 0.5, 14.0, text_color);
    } else {
        ui_text_centered(font, s, x + w * 0.5, y + h * 0.5, 14.0, text_color);
    }
}

fn shore_y(shore: f32, x: f32, now: f32) -> f32 {
    shore
        + (x * 0.016 + now * 1.35).sin() * 4.5
        + (x * 0.007 - now * 0.9).sin() * 2.8
}

fn draw_build(x: f32, y: f32, plan: Plan, alpha: f32) {
    match plan {
        Plan::Path => {
            rounded_rect(x - 22.0, y - 15.0, 44.0, 32.0, 7.0, color(0x523627, 0.25 * alpha));
            rounded_rect(x - 21.0, y - 17.0, 42.0, 31.0, 6.0, color(0x8d573b, alpha));
            // Side stringers
            rounded_rect(x - 17.0, y - 15.0, 4.0, 27.0, 1.5, color(0x6d412c, alpha));
            rounded_rect(x + 13.0, y - 15.0, 4.0, 27.0, 1.5, color(0x6d412c, alpha));
            for slat in -1..=1 {
                let sy_off = slat as f32 * 9.0;
                rounded_rect(
                    x - 19.0,
                    y - 4.5 + sy_off,
                    38.0,
                    6.5,
                    2.0,
                    color(if slat == 0 { 0xd29764 } else { 0xc38756 }, alpha),
                );
                // Plank highlight & nail heads
                draw_line(
                    x - 16.0,
                    y - 3.5 + sy_off,
                    x + 16.0,
                    y - 3.5 + sy_off,
                    1.0,
                    color(0xffe1b0, 0.45 * alpha),
                );
                draw_circle(x - 15.0, y - 1.5 + sy_off, 1.1, color(0x5b3726, 0.7 * alpha));
                draw_circle(x + 15.0, y - 1.5 + sy_off, 1.1, color(0x5b3726, 0.7 * alpha));
            }
        }
        Plan::Breakwater => {
            rounded_rect(x - 23.0, y - 9.0, 46.0, 22.0, 7.0, color(0x2d484d, 0.28 * alpha));
            rounded_rect(x - 22.0, y - 11.0, 44.0, 20.0, 6.0, color(0xdab881, alpha));
            // Stone base accents
            for (ox, oy, rx) in [(-12.0, 2.0, 6.0), (0.0, 3.0, 7.0), (12.0, 2.0, 6.0)] {
                draw_ellipse(x + ox, y + oy, rx, 4.2, 0.0, color(0x889b99, 0.85 * alpha));
            }
            for post in 0..4 {
                let px = x - 15.0 + post as f32 * 10.0;
                rounded_rect(px - 2.5, y - 15.0, 5.0, 21.0, 2.0, color(0x754d37, alpha));
                draw_circle(px, y - 14.0, 2.0, color(0xa67454, alpha));
            }
            draw_line(
                x - 19.0,
                y - 4.0,
                x + 19.0,
                y - 4.0,
                2.5,
                color(0x50878a, 0.88 * alpha),
            );
        }
    }
}

fn draw_shell(font: &Font, x: f32, y: f32, qty: u32, bob: f32, now: f32, hovered: bool) {
    let dy = (now * 2.4 + bob).sin() * 1.8;
    let pulse = if hovered {
        0.26
    } else {
        0.09 + (now * 3.0 + bob).sin().abs() * 0.09
    };
    draw_circle(x, y + dy, if hovered { 25.0 } else { 22.0 }, color(0xffd47b, pulse));
    if hovered {
        draw_circle_lines(x, y + dy, 22.0, 1.8, color(0xffe8a6, 0.85));
    }
    draw_ellipse(x, y + 9.0, 13.0, 4.5, 0.0, color(0x674939, 0.22));
    // Smooth scalloped fan shell
    draw_circle(x, y + 2.0 + dy, 10.5, color(0xf3ba64, 1.0));
    for rib in -2..=2 {
        let a = rib as f32 * 0.34 - std::f32::consts::FRAC_PI_2;
        let rx = x + a.cos() * 10.5;
        let ry = y + 3.0 + dy + a.sin() * 9.5;
        draw_circle(rx, ry, 4.0, color(if rib % 2 == 0 { 0xffdc88 } else { 0xf5c06b }, 1.0));
        draw_line(x, y + 7.0 + dy, rx, ry, 1.3, color(0xc98643, 0.45));
    }
    draw_ellipse(x, y + 6.0 + dy, 5.5, 3.2, 0.0, color(0xfff4cf, 0.95));
    draw_circle(x - 2.5, y - 3.5 + dy, 2.2, color(0xffffff, 0.85));
    rounded_rect(x + 8.0, y - 5.0, 17.0, 16.0, 6.0, color(0x164752, 0.92));
    ui_text_centered(
        font,
        &qty.to_string(),
        x + 16.5,
        y + 3.0,
        11.0,
        color(0xfff0c4, 1.0),
    );
}

fn draw_turtle(t: &Turtle, now: f32) {
    let a = t.swim_fade.clamp(0.0, 1.0);
    let bob = (t.wiggle * 2.0).sin() * 1.4;
    let paddle = (t.wiggle * 4.5).sin() * 0.45;
    let ca = t.heading.cos();
    let sa = t.heading.sin();
    let rot = |lx: f32, ly: f32| (t.x + lx * ca - ly * sa, t.y + bob + lx * sa + ly * ca);

    if t.nudge > 0.0 {
        let pulse = 0.25 + (now * 8.0).sin().abs() * 0.2;
        draw_circle(t.x, t.y + bob, 16.0, color(0xa8f5d8, pulse * a));
    }

    let (sx, sy) = rot(0.0, 3.0);
    draw_ellipse(sx, sy, 12.0, 7.0, t.heading, color(0x334d4a, 0.18 * a));

    // Flippers
    for (lx, ly, rx, ry, ang, tint) in [
        (4.0, -8.0, 6.0, 3.2, -0.55 - paddle, 0x79b98c),
        (4.0, 8.0, 6.0, 3.2, 0.55 + paddle, 0x79b98c),
        (-7.0, -6.5, 5.0, 2.8, 0.55 + paddle, 0x66a982),
        (-7.0, 6.5, 5.0, 2.8, -0.55 - paddle, 0x66a982),
    ] {
        let (fx, fy) = rot(lx, ly);
        draw_ellipse(fx, fy, rx, ry, t.heading + ang, color(tint, a));
    }

    // Shell + carapace scutes
    let (bx, by) = rot(0.0, 0.0);
    draw_ellipse(bx, by, 12.0, 8.5, t.heading, color(0x286a5b, a));
    let (ix, iy) = rot(-0.5, 0.0);
    draw_ellipse(ix, iy, 8.5, 5.5, t.heading, color(0x81c797, a));
    let (cx1, cy1) = rot(-1.0, 0.0);
    draw_ellipse(cx1, cy1, 4.2, 2.8, t.heading, color(0x4f9c78, 0.85 * a));

    // Head & eyes
    let (hx, hy) = rot(10.5, 0.0);
    draw_circle(hx, hy, 4.6, color(0x9bd39f, a));
    let (ex1, ey1) = rot(12.0, -2.0);
    let (ex2, ey2) = rot(12.0, 2.0);
    draw_circle(ex1, ey1, 1.2, color(0x143f4b, a));
    draw_circle(ex2, ey2, 1.2, color(0x143f4b, a));

    // Stun indicator (spinning seafoam stars)
    if t.stun > 0.0 {
        for s in 0..3 {
            let ang = now * 6.5 + s as f32 * std::f32::consts::TAU / 3.0;
            draw_circle(
                t.x + ang.cos() * 11.0,
                t.y - 11.0 + ang.sin() * 3.5,
                2.2,
                color(0xd8fff9, 0.9),
            );
        }
    }
}

#[macroquad::main(conf)]
async fn main() {
    let font = load_ttf_font("assets/fonts/AtkinsonHyperlegible-Regular.ttf")
        .await
        .expect("bundled UI font must load");
    let beach = load_texture("assets/tidekeepers-beach.png")
        .await
        .expect("painted beach background must load");
    beach.set_filter(FilterMode::Linear);
    let mut sfx = Sfx::init().await;
    let mut game = Game::new(0x71de2026);

    loop {
        let dt = get_frame_time().min(0.05);
        let now = get_time() as f32;
        let sw = screen_width().max(1.0);
        let sh = screen_height().max(1.0);
        let sx = W / sw;
        let sy = H / sh;

        let shake_x = if game.shake > 0.0 {
            (now * 47.0).sin() * game.shake * 7.0
        } else {
            0.0
        };
        let shake_y = if game.shake > 0.0 {
            (now * 61.0).cos() * game.shake * 5.0
        } else {
            0.0
        };

        let cam = Camera2D {
            target: vec2(W / 2.0 + shake_x, H / 2.0 + shake_y),
            zoom: vec2(2.0 / W, 2.0 / H),
            ..Default::default()
        };
        set_camera(&cam);

        let light_phase = game.phase();
        clear_background(color(0x214453, 1.0));
        draw_texture_ex(
            &beach,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(W, H)),
                source: Some(Rect::new(104.0, 0.0, 1423.0, 923.0)),
                ..Default::default()
            },
        );

        let (sky_tint, sky_alpha) = match light_phase {
            0 => (0xffdfa0, 0.03),
            1 => (0xf1846f, 0.08),
            _ => (0xb55d7a, 0.14),
        };
        draw_rectangle(0.0, 0.0, W, 210.0, color(sky_tint, sky_alpha));

        // Nest marker
        draw_ellipse(500.0, 233.0, 42.0, 14.0, 0.0, color(0x8e5739, 0.32));
        draw_ellipse(500.0, 229.0, 34.0, 10.5, 0.0, color(0xd2975a, 0.92));
        draw_ellipse(500.0, 229.0, 24.0, 6.8, 0.0, color(0xb37444, 0.72));
        for straw in 0..12 {
            let angle = straw as f32 * std::f32::consts::TAU / 12.0;
            draw_line(
                500.0 + angle.cos() * 14.0,
                229.0 + angle.sin() * 4.5,
                500.0 + angle.cos() * 31.0,
                229.0 + angle.sin() * 9.5,
                1.6,
                color(0x9c6542, 0.8),
            );
        }
        for (ex, ey) in [(-10.0, 226.5), (0.0, 225.0), (10.0, 226.5)] {
            draw_ellipse(500.0 + ex, ey + 1.0, 5.5, 4.2, 0.0, color(0x7c4e32, 0.25));
            draw_ellipse(500.0 + ex, ey, 5.2, 4.0, 0.0, color(0xfff1d2, 0.96));
            draw_circle(500.0 + ex - 1.2, ey - 1.0, 1.3, color(0xffffff, 0.75));
        }

        // Sand tracks
        for tr in &game.tracks {
            let a = (1.0 - tr.age / 3.6) * 0.25;
            draw_circle(tr.x - 3.0, tr.y, 1.5, color(0x8e6143, a));
            draw_circle(tr.x + 3.0, tr.y + 1.0, 1.5, color(0x8e6143, a));
        }

        // Organic undulating shoreline & translucent water (lets painted sunset surf shine through)
        let shore = game.shore();
        let segs = 40;
        let seg_w = W / segs as f32;
        for j in 0..segs {
            let x0 = j as f32 * seg_w;
            let x1 = x0 + seg_w;
            let y0 = shore_y(shore, x0, now);
            let y1 = shore_y(shore, x1, now);
            let mid_y = (y0 + y1) * 0.5;
            // Wet sand sheen just above waterline
            draw_triangle(
                vec2(x0, y0 - 13.0),
                vec2(x1, y1 - 13.0),
                vec2(x0, y0 + 2.0),
                color(0x8e5739, 0.16),
            );
            draw_triangle(
                vec2(x1, y1 - 13.0),
                vec2(x1, y1 + 2.0),
                vec2(x0, y0 + 2.0),
                color(0x8e5739, 0.16),
            );
            // Shallow sunlit surf
            let shelf0 = (y0 + 30.0).min(H);
            let shelf1 = (y1 + 30.0).min(H);
            draw_triangle(
                vec2(x0, y0),
                vec2(x1, y1),
                vec2(x0, shelf0),
                color(0x1b8d96, 0.52),
            );
            draw_triangle(
                vec2(x1, y1),
                vec2(x1, shelf1),
                vec2(x0, shelf0),
                color(0x1b8d96, 0.52),
            );
            // Deeper sea
            if shelf0 < H || shelf1 < H {
                draw_triangle(
                    vec2(x0, shelf0),
                    vec2(x1, shelf1),
                    vec2(x0, H),
                    color(0x0c6372, 0.78),
                );
                draw_triangle(
                    vec2(x1, shelf1),
                    vec2(x1, H),
                    vec2(x0, H),
                    color(0x0c6372, 0.78),
                );
            }
            // Seafoam edge
            draw_line(x0, y0 + 1.5, x1, y1 + 1.5, 4.5, color(0xbefcf0, 0.42));
            draw_line(x0, y0, x1, y1, 2.2, color(0xf4fff6, 0.9));
            if j % 3 == 0 {
                draw_ellipse(
                    (x0 + x1) * 0.5,
                    mid_y + 10.0 + (now * 1.8 + j as f32).sin() * 2.0,
                    16.0,
                    2.4,
                    0.0,
                    color(0xd8fff5, 0.22),
                );
            }
        }
        for j in 0..8 {
            let x = (j as f32 * 185.0 + now * (11.0 + j as f32 * 1.4)) % 1120.0 - 60.0;
            let y = (shore + 18.0 + (j % 4) as f32 * 14.0).min(H - 12.0);
            draw_ellipse(x, y, 68.0, 3.0, 0.0, color(0xc4fff0, 0.14));
            draw_line(x - 36.0, y, x + 28.0, y - 0.5, 1.3, color(0xe4fff8, 0.3));
        }

        let (raw_mx, raw_my) = mouse_position();
        let (mx_log, my_log) = (raw_mx * sx, raw_my * sy);
        let ui_interactive = game.running && !game.paused && !game.over;

        // Subtle grid dots when building
        let active_plan = game.selected.iter().take(game.players).flatten().next().copied();
        if active_plan.is_some() {
            for c in 0..GRID_COLS {
                for r in 0..GRID_ROWS {
                    let (cx, cy) = grid_center(c, r);
                    if cy < shore - 10.0 && cy < 568.0 {
                        draw_circle(cx, cy, 2.0, color(0xfff2cc, 0.34));
                    }
                }
            }
        }

        // Shell patches
        for p in &game.patches {
            if p.qty > 0 {
                let hovered = ui_interactive && (p.x - mx_log).hypot(p.y - my_log) < 28.0;
                draw_shell(&font, p.x, p.y, p.qty, p.bob, now, hovered);
            }
        }

        // Builds (Boardwalk Paths & Breakwaters)
        for b in &game.builds {
            let forming = b.build > 0.0;
            let alpha = if forming { 0.62 } else { 0.98 };
            draw_build(b.x, b.y, b.plan, alpha);
            if b.flash > 0.0 {
                rounded_rect(
                    b.x - 23.0,
                    b.y - 19.0,
                    46.0,
                    34.0,
                    7.0,
                    color(0xffffff, (b.flash / 0.35) * 0.45),
                );
            }
            if !forming && b.hp < b.max {
                let hovered = ui_interactive && (b.x - mx_log).hypot(b.y - my_log) < 28.0;
                let pulse = if hovered {
                    0.95
                } else {
                    0.55 + (now * 5.0).sin().abs() * 0.38
                };
                draw_circle_lines(b.x, b.y, if hovered { 29.0 } else { 27.0 }, 2.4, color(0xff947a, pulse));
                rounded_rect(b.x - 21.0, b.y - 33.0, 42.0, 15.0, 6.0, color(0xc85545, 0.95));
                ui_text_centered(&font, "FIX · 1", b.x, b.y - 25.5, 10.0, color(0xfff5e0, 1.0));
            }
            if forming {
                let frac = 1.0 - (b.build / b.build_total).clamp(0.0, 1.0);
                draw_arc(b.x, b.y - 26.0, 12, 16.0, 0.0, 360.0 * frac, 3.0, color(0xffefa3, 1.0));
            } else {
                rounded_rect(b.x - 19.0, b.y + 16.0, 38.0, 4.0, 2.0, color(0x133841, 0.55));
                rounded_rect(
                    b.x - 19.0,
                    b.y + 16.0,
                    38.0 * (b.hp / b.max).clamp(0.0, 1.0),
                    4.0,
                    2.0,
                    color(if b.hp / b.max > 0.45 { 0x75d7aa } else { 0xff9472 }, 0.95),
                );
            }
        }

        // Waves & Warning Lanes
        for w in &game.waves {
            if w.warn > 0.0 {
                let pulse = 0.55 + (now * 5.0).sin().abs() * 0.45;
                let lane_top = 222.0;
                let lane_h = (shore - lane_top).max(0.0);
                draw_rectangle(
                    w.x - w.width * 0.5,
                    lane_top,
                    w.width,
                    lane_h,
                    color(0x51dacc, 0.05 + pulse * 0.06),
                );
                draw_line(
                    w.x - w.width * 0.5,
                    shore - 2.0,
                    w.x - w.width * 0.5,
                    lane_top,
                    1.8,
                    color(0x9ffff0, pulse * 0.62),
                );
                draw_line(
                    w.x + w.width * 0.5,
                    shore - 2.0,
                    w.x + w.width * 0.5,
                    lane_top,
                    1.8,
                    color(0x9ffff0, pulse * 0.62),
                );
                let label = format!("WAVE IN {:.0}s", w.warn.ceil());
                soft_panel(
                    w.x - 52.0,
                    shore - 36.0,
                    104.0,
                    24.0,
                    8.0,
                    color(0x0d4753, 0.92),
                    color(0x9ffff0, 0.55),
                );
                ui_text_centered(&font, &label, w.x, shore - 25.5, 11.5, color(0xefffff, 1.0));
                let bar_w = 92.0 * (1.0 - w.warn / w.warn_total).clamp(0.0, 1.0);
                rounded_rect(w.x - 46.0, shore - 14.0, bar_w, 3.0, 1.5, color(0x88f5e5, 0.95));
            } else {
                let segments = 36;
                let left = w.x - w.width * 0.52;
                let step = w.width * 1.04 / segments as f32;
                for segment in 0..segments {
                    let x0 = left + segment as f32 * step;
                    let x1 = x0 + step;
                    let crest = |x: f32| {
                        w.y + (x * 0.032 + now * 4.0).sin() * 5.5
                            + (x * 0.014 - now * 2.2).sin() * 3.0
                    };
                    let y0 = crest(x0);
                    let y1 = crest(x1);
                    let depth = 22.0 + (now * 2.3 + segment as f32 * 0.4).sin().abs() * 6.0;
                    draw_triangle(
                        vec2(x0, y0),
                        vec2(x1, y1),
                        vec2(x0, y0 + depth),
                        color(0x1f9ea0, 0.72),
                    );
                    draw_triangle(
                        vec2(x1, y1),
                        vec2(x1, y1 + depth),
                        vec2(x0, y0 + depth),
                        color(0x137b86, 0.78),
                    );
                    draw_line(x0, y0 + 4.0, x1, y1 + 4.0, 5.0, color(0x9ff7ea, 0.35));
                    draw_line(x0, y0, x1, y1, 3.2, color(0xf0fff7, 0.92));
                }
            }
        }

        // Rescue splashes
        for splash in &game.splashes {
            let progress = (splash.age / 0.95).clamp(0.0, 1.0);
            let fade = 1.0 - progress;
            let scale = if splash.big { 1.35 } else { 1.0 };
            draw_ellipse(
                splash.x,
                splash.y + 6.0,
                (12.0 + progress * 34.0) * scale,
                5.0 + progress * 9.0,
                0.0,
                color(0x66e2d0, fade * 0.45),
            );
            for bit in 0..8 {
                let angle = bit as f32 * std::f32::consts::TAU / 8.0;
                let radius = (10.0 + progress * 36.0) * scale;
                let tint = if bit % 2 == 0 { 0xffd77e } else { 0x9cf3df };
                draw_circle(
                    splash.x + angle.cos() * radius,
                    splash.y + angle.sin() * radius * 0.55 - progress * 5.0,
                    3.0 - progress * 1.8,
                    color(tint, fade),
                );
            }
        }

        // Turtles
        for t in &game.turtles {
            if t.active {
                if ui_interactive
                    && active_plan.is_none()
                    && !t.rescuing
                    && (t.x - mx_log).hypot(t.y - my_log) < 22.0
                {
                    draw_circle_lines(t.x, t.y, 17.0, 1.6, color(0xb8fae0, 0.72));
                }
                draw_turtle(t, now);
            }
        }

        // Particles & Floating Popups
        for p in &game.particles {
            let fade = (1.0 - p.age / p.life).clamp(0.0, 1.0);
            draw_circle(p.x, p.y, p.size * fade, color(p.tint, fade));
        }
        for pop in &game.popups {
            let fade = (1.0 - pop.age / pop.life).clamp(0.0, 1.0);
            ui_text_centered(&font, &pop.text, pop.x, pop.y, 13.0, color(pop.tint, fade));
        }

        // Multi-player cursors
        for (i, c) in game.cursors.iter().enumerate() {
            if let Some((cx, cy)) = c {
                draw_circle_lines(
                    *cx,
                    *cy,
                    12.0,
                    2.0,
                    color([0xff8c74, 0x9ce8d6, 0xc9abff, 0xffdd8a][i], 0.9),
                );
            }
        }

        // Tutorial step 2 route hint (aligned to grid!)
        if game.tutorial && game.running && game.step == 1 {
            let pulse = 0.45 + (now * 3.2).sin().abs() * 0.35;
            let (gx, gy) = grid_center(10, 2);
            rounded_rect(gx - 21.0, gy - 17.0, 42.0, 34.0, 6.0, color(0xffd782, 0.34));
            draw_rectangle_lines(gx - 21.0, gy - 17.0, 42.0, 34.0, 2.0, color(0xffedb1, pulse));
        }

        // Build hover preview (ghost sprite + unified grid snap!)
        if let Some(plan) = active_plan {
            let pointer = game
                .cursors
                .iter()
                .take(game.players)
                .flatten()
                .next()
                .copied()
                .unwrap_or((mx_log, my_log));
            let max_y = (shore - 10.0).min(568.0);
            if pointer.0 >= GRID_LEFT
                && pointer.0 <= GRID_LEFT + GRID_COLS as f32 * GRID
                && pointer.1 >= GRID_TOP
                && pointer.1 <= max_y
            {
                let (c, r) = grid_cell(pointer.0, pointer.1);
                let (gx, gy) = grid_center(c, r);
                if gy <= max_y {
                    let open = game
                        .builds
                        .iter()
                        .all(|b| (b.x - gx).hypot(b.y - gy) >= 30.0);
                    let tint = if open {
                        if plan == Plan::Path { 0xffd782 } else { 0x8ef5e5 }
                    } else {
                        0xf07668
                    };
                    if open {
                        draw_build(gx, gy, plan, 0.52);
                    }
                    rounded_rect(gx - 22.0, gy - 18.0, 44.0, 36.0, 7.0, color(tint, 0.18));
                    draw_rectangle_lines(gx - 22.0, gy - 18.0, 44.0, 36.0, 2.0, color(tint, 0.92));
                }
            }
        }

        // Top & Bottom HUD
        if game.running || game.over {
            soft_panel(
                8.0,
                7.0,
                984.0,
                60.0,
                14.0,
                color(0x103a44, 0.90),
                color(0xf0dba9, 0.36),
            );
            draw_circle(34.0, 37.0, 16.0, color(0x276f70, 1.0));
            draw_ellipse(33.0, 37.0, 8.0, 5.0, 0.0, color(0x9de0ac, 1.0));
            draw_circle(39.0, 35.0, 4.0, color(0xb6e9ac, 1.0));
            ui_text(&font, "TIDEKEEPERS", 58.0, 32.0, 19.0, color(0xffedc7, 1.0));
            let phase = ["CALM SHORE", "RISING SURF", "HIGH TIDE"][game.phase()];
            ui_text(&font, phase, 58.0, 51.0, 12.0, color(0xa8e4d5, 1.0));

            rounded_rect(256.0, 14.0, 232.0, 46.0, 11.0, color(0x0b343e, 0.65));
            ui_text(
                &font,
                &format_time(game.time),
                270.0,
                40.0,
                21.0,
                color(0xffe4a9, 1.0),
            );
            ui_text(
                &font,
                &format!("HIGH TIDE IN {}", format_time(MATCH_LENGTH - game.time)),
                336.0,
                38.0,
                13.0,
                color(0xf2f2d9, 1.0),
            );

            // Rescued bar
            ui_text(
                &font,
                &format!("RESCUED {:02} / {}", game.rescued, GOAL),
                520.0,
                32.0,
                13.0,
                color(0xffe6a0, 1.0),
            );
            if game.rescue_streak > 0 {
                let chain_pos = ((game.rescue_streak - 1) % 5) + 1;
                let chain_lbl = if chain_pos == 5 {
                    "CHAIN 5/5!".to_string()
                } else {
                    format!("CHAIN {}/5", chain_pos)
                };
                ui_text(&font, &chain_lbl, 645.0, 32.0, 11.0, color(0xb6f7e0, 0.95));
            }
            rounded_rect(520.0, 42.0, 210.0, 8.0, 4.0, color(0x082f3a, 0.92));
            rounded_rect(
                520.0,
                42.0,
                210.0 * (game.rescued as f32 / GOAL as f32).clamp(0.0, 1.0),
                8.0,
                4.0,
                color(0xf6bf69, 1.0),
            );

            // Sound & Pause buttons inside top bar
            pill(
                &font,
                754.0,
                16.0,
                108.0,
                42.0,
                if sfx.muted { "MUTED" } else { "SOUND" },
                sfx.muted,
                hit(mx_log, my_log, 754.0, 16.0, 108.0, 42.0),
            );
            pill(
                &font,
                872.0,
                16.0,
                108.0,
                42.0,
                if game.paused { "RESUME" } else { "PAUSE" },
                game.paused,
                hit(mx_log, my_log, 872.0, 16.0, 108.0, 42.0),
            );

            // Tools drawer
            if game.debug_open {
                let speed_lbl = if game.speed == 1.0 {
                    "SPEED 1×"
                } else if game.speed == 2.0 {
                    "SPEED 2×"
                } else {
                    "SPEED 4×"
                };
                pill(
                    &font,
                    12.0,
                    76.0,
                    148.0,
                    36.0,
                    speed_lbl,
                    false,
                    hit(mx_log, my_log, 12.0, 76.0, 148.0, 36.0),
                );
                pill(
                    &font,
                    168.0,
                    76.0,
                    96.0,
                    36.0,
                    "+30 SEC",
                    false,
                    hit(mx_log, my_log, 168.0, 76.0, 96.0, 36.0),
                );
                pill(
                    &font,
                    272.0,
                    76.0,
                    86.0,
                    36.0,
                    "WAVE",
                    false,
                    hit(mx_log, my_log, 272.0, 76.0, 86.0, 36.0),
                );
                let players_label = if game.players < 4 {
                    format!("PLAYERS {} · ADD", game.players)
                } else {
                    "PLAYERS 4 · RESET".to_string()
                };
                pill(
                    &font,
                    366.0,
                    76.0,
                    214.0,
                    36.0,
                    &players_label,
                    false,
                    hit(mx_log, my_log, 366.0, 76.0, 214.0, 36.0),
                );
                pill(
                    &font,
                    590.0,
                    76.0,
                    134.0,
                    36.0,
                    "CLOSE TOOLS",
                    true,
                    hit(mx_log, my_log, 590.0, 76.0, 134.0, 36.0),
                );
            } else {
                pill(
                    &font,
                    12.0,
                    76.0,
                    104.0,
                    34.0,
                    "TOOLS",
                    false,
                    hit(mx_log, my_log, 12.0, 76.0, 104.0, 34.0),
                );
            }

            // Non-overlapping toast at top-center
            if game.toast_time > 0.0 && !game.debug_open {
                soft_panel(
                    260.0,
                    74.0,
                    480.0,
                    32.0,
                    11.0,
                    color(0x103a44, 0.92),
                    color(0xffdb9d, 0.6),
                );
                ui_text_centered(&font, &game.toast, 500.0, 90.0, 13.0, color(0xffefcf, 1.0));
            }

            // Bottom action dock
            soft_panel(
                8.0,
                570.0,
                984.0,
                74.0,
                14.0,
                color(0x103a44, 0.92),
                color(0xf0dba9, 0.34),
            );
            draw_circle(38.0, 607.0, 12.0, color(0xffdd91, 1.0));
            let shell_label = if game.shells == 1 {
                "1 SHELL".to_string()
            } else {
                format!("{} SHELLS", game.shells)
            };
            ui_text(&font, &shell_label, 58.0, 614.0, 19.0, color(0xffedc7, 1.0));

            let hint = if active_plan == Some(Plan::Path) {
                "Click or drag across dry sand to lay Path (Esc to cancel)"
            } else if active_plan == Some(Plan::Breakwater) {
                "Click dry sand to place Breakwater (Esc to cancel)"
            } else if game.tutorial && game.step == 0 {
                "STEP 1 · Tap a glowing shell patch to gather shells."
            } else if game.tutorial && game.step == 1 {
                "STEP 2 · Tap Build Path, then tap the lit sand tile."
            } else {
                "Drag shells · [1] Path · [2] Breakwater · Tap turtles to nudge"
            };
            ui_text(&font, hint, 166.0, 612.0, 12.5, color(0xcbece3, 0.95));

            let path_active = active_plan == Some(Plan::Path);
            let bw_active = active_plan == Some(Plan::Breakwater);
            let path_label = if path_active {
                "CANCEL PATH"
            } else {
                "BUILD PATH · 3"
            };
            let bw_label = if bw_active {
                "CANCEL WALL"
            } else {
                "BREAKWATER · 4"
            };
            pill(
                &font,
                520.0,
                578.0,
                230.0,
                62.0,
                path_label,
                path_active,
                hit(mx_log, my_log, 520.0, 578.0, 230.0, 62.0),
            );
            pill(
                &font,
                760.0,
                578.0,
                226.0,
                62.0,
                bw_label,
                bw_active,
                hit(mx_log, my_log, 760.0, 578.0, 226.0, 62.0),
            );
        }

        // Intro modal
        if game.tutorial && !game.running {
            draw_rectangle(0.0, 0.0, W, H, color(0x183746, 0.42));
            soft_panel(
                276.0,
                148.0,
                448.0,
                352.0,
                20.0,
                color(0xfff0d3, 0.99),
                color(0xc98157, 0.88),
            );
            rounded_rect(294.0, 164.0, 5.0, 318.0, 2.0, color(0xd67a58, 0.85));
            ui_text_centered(
                &font,
                "HELP 12 TURTLES REACH THE SEA",
                500.0,
                192.0,
                20.0,
                color(0x185562, 1.0),
            );
            ui_text_centered(
                &font,
                "Gather shells. Build boardwalk paths & breakwaters.",
                500.0,
                230.0,
                15.0,
                color(0x31575b, 1.0),
            );
            ui_text_centered(
                &font,
                "Beat high tide in a three-minute round.",
                500.0,
                256.0,
                15.0,
                color(0x31575b, 1.0),
            );
            let demo_turtle = Turtle {
                x: 500.0,
                y: 306.0,
                speed: 0.0,
                nudge: 0.0,
                stun: 0.0,
                knockback_vy: 0.0,
                active: true,
                rescuing: false,
                swim_fade: 1.0,
                wiggle: now * 2.0,
                heading: 0.0,
                path: vec![],
                path_at: 0,
                path_version: 0,
                track_timer: 0.0,
            };
            draw_turtle(&demo_turtle, now);
            pill(
                &font,
                385.0,
                350.0,
                230.0,
                55.0,
                "START QUICK LESSON",
                true,
                hit(mx_log, my_log, 385.0, 350.0, 230.0, 55.0),
            );
            pill(
                &font,
                406.0,
                417.0,
                188.0,
                38.0,
                "SKIP · PLAY NOW",
                false,
                hit(mx_log, my_log, 406.0, 417.0, 188.0, 38.0),
            );
        }

        // Tutorial highlight
        if game.tutorial && game.running && game.step < 2 {
            let pulse = 0.48 + (now * 4.0).sin().abs() * 0.42;
            match game.step {
                0 => {
                    if let Some(patch) = game.patches.iter().find(|patch| patch.qty > 0) {
                        draw_circle_lines(patch.x, patch.y, 26.0, 3.0, color(0xffd271, pulse));
                        rounded_rect(
                            patch.x - 48.0,
                            patch.y - 44.0,
                            96.0,
                            21.0,
                            7.0,
                            color(0x123f49, 0.94),
                        );
                        ui_text_centered(
                            &font,
                            "TAP TO COLLECT",
                            patch.x,
                            patch.y - 33.5,
                            11.0,
                            color(0xffedc7, 1.0),
                        );
                    }
                }
                1 => draw_rectangle_lines(518.0, 576.0, 234.0, 66.0, 3.0, color(0xffd271, pulse)),
                _ => {}
            }
        }

        // Pause overlay
        if game.paused && !game.over && game.running {
            draw_rectangle(0.0, 0.0, W, H, color(0x0b3139, 0.64));
            soft_panel(
                325.0,
                210.0,
                350.0,
                220.0,
                20.0,
                color(0xfff0d3, 0.99),
                color(0xc98157, 0.88),
            );
            ui_text_centered(&font, "SHORE PAUSED", 500.0, 255.0, 22.0, color(0x185562, 1.0));
            pill(
                &font,
                390.0,
                298.0,
                220.0,
                48.0,
                "RESUME",
                true,
                hit(mx_log, my_log, 390.0, 298.0, 220.0, 48.0),
            );
            pill(
                &font,
                390.0,
                358.0,
                220.0,
                44.0,
                "NEW SHORE",
                false,
                hit(mx_log, my_log, 390.0, 358.0, 220.0, 44.0),
            );
        }

        // Game Over modal
        if game.over {
            draw_rectangle(0.0, 0.0, W, H, color(0x0b3139, 0.76));
            soft_panel(
                300.0,
                205.0,
                400.0,
                240.0,
                20.0,
                color(0xfff0d3, 0.99),
                color(0xc98157, 0.88),
            );
            ui_text_centered(
                &font,
                if game.won {
                    "ALL TOGETHER, HOME!"
                } else {
                    "THE TIDE HAS TURNED"
                },
                500.0,
                258.0,
                23.0,
                color(0x185562, 1.0),
            );
            ui_text_centered(
                &font,
                &format!("{} hatchlings reached the ocean", game.rescued),
                500.0,
                302.0,
                16.0,
                color(0x31575b, 1.0),
            );
            pill(
                &font,
                390.0,
                366.0,
                220.0,
                54.0,
                "NEW SHORE",
                true,
                hit(mx_log, my_log, 390.0, 366.0, 220.0, 54.0),
            );
        }

        // Sound toggle click check (before game.click so it works even while paused)
        let mut handled_sound = false;
        if is_mouse_button_pressed(MouseButton::Left) && (get_time() - game.last_touch_time) > 0.35
        {
            if (game.running || game.over) && hit(mx_log, my_log, 754.0, 16.0, 108.0, 42.0) {
                sfx.muted = !sfx.muted;
                handled_sound = true;
            }
            if !handled_sound {
                game.click(mx_log, my_log, 0, &sfx);
            }
        } else if is_mouse_button_down(MouseButton::Left)
            && (get_time() - game.last_touch_time) > 0.35
        {
            game.drag(mx_log, my_log, 0, &sfx);
        }
        if is_mouse_button_pressed(MouseButton::Right) || is_key_pressed(KeyCode::Escape) {
            game.selected = [None; 4];
        }

        let touches = touches();
        for t in touches.iter() {
            game.last_touch_time = get_time();
            let player = t.id as usize % game.players.max(1);
            if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                game.cursors[player] = None;
            } else {
                game.cursors[player] = Some((t.position.x * sx, t.position.y * sy));
            }
            let (tx, ty) = (t.position.x * sx, t.position.y * sy);
            if t.phase == TouchPhase::Started {
                if (game.running || game.over) && hit(tx, ty, 754.0, 16.0, 108.0, 42.0) {
                    sfx.muted = !sfx.muted;
                } else {
                    game.click(tx, ty, player, &sfx);
                }
            } else if t.phase == TouchPhase::Moved {
                game.drag(tx, ty, player, &sfx);
            }
        }

        if game.running && !game.over {
            if is_key_pressed(KeyCode::Space) {
                game.paused = !game.paused;
            }
            if is_key_pressed(KeyCode::Key1) {
                if game.selected[0] == Some(Plan::Path) {
                    game.selected[0] = None;
                } else if game.shells >= Plan::Path.cost() {
                    game.selected[0] = Some(Plan::Path);
                } else {
                    game.toast("Collect more shells for a Path.");
                }
            }
            if is_key_pressed(KeyCode::Key2) {
                if game.selected[0] == Some(Plan::Breakwater) {
                    game.selected[0] = None;
                } else if game.shells >= Plan::Breakwater.cost() {
                    game.selected[0] = Some(Plan::Breakwater);
                } else {
                    game.toast("Collect more shells for a Breakwater.");
                }
            }
            if is_key_pressed(KeyCode::M) {
                sfx.muted = !sfx.muted;
            }
        }
        if is_key_pressed(KeyCode::W) {
            game.spawn_wave(&sfx);
        }

        game.update(dt, &sfx);
        next_frame().await;
    }
}

fn format_time(t: f32) -> String {
    let s = t.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}
