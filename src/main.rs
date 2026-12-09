use macroquad::prelude::*;
use std::collections::HashSet;

const W: f32 = 1000.0;
const H: f32 = 650.0;
const GRID: f32 = 48.0;
const MATCH_LENGTH: f32 = 180.;
const GOAL: u32 = 12;

fn conf() -> Conf {
    Conf {
        window_title: "Tidekeepers · Keep the shore together".into(),
        window_width: 1000,
        window_height: 650,
        window_resizable: true,
        // Keep HUD glyphs crisp on Retina and other high-density mobile screens.
        high_dpi: true,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Plan {
    Fortress,
    Wall,
    Channel,
    Canopy,
    Beacon,
}
impl Plan {
    fn cost(self) -> [u32; 3] {
        match self {
            Self::Fortress => [7, 2, 4],
            Self::Wall => [3, 5, 2],
            Self::Channel => [3, 0, 0],
            Self::Canopy => [4, 3, 3],
            Self::Beacon => [5, 1, 3],
        }
    }
    fn hp(self) -> f32 {
        match self {
            Self::Fortress => 100.,
            Self::Wall => 68.,
            Self::Channel => 44.,
            Self::Canopy => 76.,
            Self::Beacon => 58.,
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
}
#[derive(Clone)]
struct Turtle {
    x: f32,
    y: f32,
    speed: f32,
    stun: f32,
    active: bool,
    wiggle: f32,
    path: Vec<(f32, f32)>,
    path_at: usize,
    path_version: u32,
}
struct Pulse {
    x: f32,
    y: f32,
    radius: f32,
    left: f32,
    keeper: usize,
}
struct Gust {
    x: f32,
    y: f32,
    dir: f32,
    left: f32,
}
struct Wave {
    x: f32,
    y: f32,
    prev: f32,
    v: f32,
    width: f32,
    warn: f32,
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
struct Gull {
    x: f32,
    y: f32,
    dir: f32,
    wob: f32,
}
struct Patch {
    x: f32,
    y: f32,
    qty: u32,
}
struct Ping {
    x: f32,
    y: f32,
    age: f32,
    player: usize,
}
struct Game {
    time: f32,
    running: bool,
    over: bool,
    won: bool,
    seed: u32,
    inv: [u32; 3],
    players: usize,
    guardians: [usize; 4],
    selected: [Option<Plan>; 4],
    lantern_modes: [bool; 4],
    ping_modes: [bool; 4],
    ability_modes: [bool; 4],
    ability_cooldowns: [f32; 4],
    builds: Vec<Build>,
    lanterns: Vec<(f32, f32, f32)>,
    turtles: Vec<Turtle>,
    waves: Vec<Wave>,
    splashes: Vec<RescueSplash>,
    gulls: Vec<Gull>,
    gusts: Vec<Gust>,
    patches: Vec<Patch>,
    pings: Vec<Ping>,
    pulses: Vec<Pulse>,
    brood: f32,
    wave_clock: f32,
    gull_clock: f32,
    wind_clock: f32,
    signal_bonus: f32,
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
}
impl Game {
    fn new(seed: u32) -> Self {
        let mut g = Self {
            time: 0.,
            running: false,
            over: false,
            won: false,
            seed,
            inv: [1, 0, 0],
            players: 1,
            guardians: [0; 4],
            selected: [None; 4],
            lantern_modes: [false; 4],
            ping_modes: [false; 4],
            ability_modes: [false; 4],
            ability_cooldowns: [0.; 4],
            builds: vec![],
            lanterns: vec![],
            turtles: vec![],
            waves: vec![],
            splashes: vec![],
            gulls: vec![],
            gusts: vec![],
            patches: vec![],
            pings: vec![],
            pulses: vec![],
            brood: 0.,
            wave_clock: 0.,
            gull_clock: 0.,
            wind_clock: 0.,
            signal_bonus: 0.,
            rescued: 0,
            toast: String::new(),
            toast_time: 0.,
            tutorial: true,
            step: 0,
            speed: 1.,
            paused: false,
            debug_open: false,
            cursors: vec![None; 4],
            nav_version: 0,
            rescue_streak: 0,
            streak_timer: 0.,
        };
        for _ in 0..5 {
            g.spawn_turtle();
        }
        for row in 0..3 {
            for col in 0..4 {
                let x = 120. + col as f32 * 240. + g.rand() * 56.;
                let y = 270. + row as f32 * 85. + g.rand() * 18.;
                let qty = 4 + (g.rand() * 3.) as u32;
                g.patches.push(Patch { x, y, qty });
            }
        }
        g
    }
    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16_777_216.
    }
    fn toast(&mut self, s: &str) {
        if self.tutorial && self.running {
            self.toast_time = 0.;
            return;
        }
        self.toast = s.into();
        self.toast_time = 2.4
    }
    fn phase(&self) -> usize {
        if self.time < 60. {
            0
        } else if self.time < 120. {
            1
        } else {
            2
        }
    }
    fn tide(&self) -> f32 {
        let t = self.time;
        if t < 60. {
            0.08 + 0.34 * t / 60.
        } else if t < 120. {
            0.42 + 0.35 * (t - 60.) / 60.
        } else {
            0.77 + 0.23 * (t - 120.) / 60.
        }
    }
    fn shore(&self) -> f32 {
        590. - self.tide() * 145.
    }
    fn wave_period(&self) -> f32 {
        [22., 15., 9.][self.phase()]
    }
    fn wave_speed(&self) -> f32 {
        [58., 88., 124.][self.phase()]
    }
    fn spawn_turtle(&mut self) {
        let x = 440. + self.rand() * 120.;
        let y = 236. + self.rand() * 35.;
        let speed = 25. + self.rand() * 5.;
        let wiggle = self.rand() * 6.;
        self.turtles.push(Turtle {
            x,
            y,
            speed,
            stun: 0.,
            active: true,
            wiggle,
            path: vec![],
            path_at: 0,
            path_version: 0,
        });
    }
    fn spawn_wave(&mut self) {
        let x = 150. + self.rand() * 700.;
        let y = self.shore() + 24.;
        let v = self.wave_speed() * (0.8 + self.rand() * 0.4);
        let width = [300., 390., 480.][self.phase()];
        let warning = if self.signal_bonus > 0. {
            10.
        } else if self
            .builds
            .iter()
            .any(|b| b.plan == Plan::Beacon && b.build <= 0.)
        {
            7.5
        } else {
            4.5
        };
        self.waves.push(Wave {
            x,
            y,
            prev: y,
            v,
            width,
            warn: warning,
            deflected: false,
            stalled: 0,
            hit: HashSet::new(),
        });
        self.toast("Surf building — follow the glowing lane!")
    }
    fn spawn_gull(&mut self) {
        let x = if self.rand() < 0.5 { -20. } else { 1020. };
        let y = 265. + self.rand() * 145.;
        let dir = if self.rand() < 0.5 { 1. } else { -1. };
        let wob = self.rand() * 8.;
        self.gulls.push(Gull { x, y, dir, wob });
    }
    fn route_for(&self, sx: f32, sy: f32) -> Vec<(f32, f32)> {
        const COLS: usize = 21;
        const ROWS: usize = 9;
        let index = |c: usize, r: usize| r * COLS + c;
        let point = |n: usize| {
            (
                (n % COLS) as f32 * GRID + GRID * 0.5,
                228. + (n / COLS) as f32 * GRID,
            )
        };
        let sc = ((sx / GRID).floor() as isize).clamp(0, COLS as isize - 1) as usize;
        let sr = (((sy - 228.) / GRID).round() as isize).clamp(0, ROWS as isize - 1) as usize;
        let start = index(sc, sr);
        let goal_row =
            (((self.shore() - 228.) / GRID).floor() as isize).clamp(0, ROWS as isize - 1) as usize;
        let count = COLS * ROWS;
        let mut cost = vec![f32::INFINITY; count];
        let mut parent = vec![usize::MAX; count];
        let mut visited = vec![false; count];
        cost[start] = 0.;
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
            let (cx, _cy) = point(current);
            if current / COLS == goal_row {
                let mut route = vec![point(current)];
                let mut walk = current;
                while parent[walk] != usize::MAX {
                    walk = parent[walk];
                    route.push(point(walk));
                }
                route.reverse();
                return route;
            }
            visited[current] = true;
            let c = current % COLS;
            let r = current / COLS;
            let neighbors = [
                c.checked_sub(1).map(|v| index(v, r)),
                (c + 1 < COLS).then(|| index(c + 1, r)),
                r.checked_sub(1).map(|v| index(c, v)),
                (r + 1 < ROWS).then(|| index(c, r + 1)),
            ];
            for next in neighbors.into_iter().flatten() {
                if visited[next] {
                    continue;
                }
                let (nx, ny) = point(next);
                let blocked = self.builds.iter().any(|b| {
                    matches!(b.plan, Plan::Fortress | Plan::Wall)
                        && (b.x - nx).abs() < 27.
                        && (b.y - ny).abs() < 27.
                });
                if blocked && next != start {
                    continue;
                }
                let channel = self.builds.iter().any(|b| {
                    b.plan == Plan::Channel && (b.x - nx).abs() < 30. && (b.y - ny).abs() < 30.
                });
                let step = if (nx - cx).abs() > 0. && channel {
                    0.72
                } else {
                    1.
                };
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
    fn guardian_for(&self, player: usize) -> usize {
        self.guardians[self.player_slot(player)]
    }
    fn activate_keeper_ability(&mut self, x: f32, y: f32, player: usize) {
        let slot = self.player_slot(player);
        if self.ability_cooldowns[slot] > 0. {
            self.toast("Keeper ability is recharging.");
            return;
        }
        let guardian = self.guardian_for(player);
        let (radius, duration) = match guardian {
            0 => (150., 14.),
            1 => (135., 18.),
            _ => (170., 12.),
        };
        self.lesson(8);
        if guardian == 0 {
            for b in &mut self.builds {
                if (b.x - x).hypot(b.y - y) < radius {
                    b.hp = (b.hp + 22.).min(b.max);
                }
            }
            self.toast("Coralie's tide brace reinforced nearby plans!");
        } else if guardian == 1 {
            self.signal_bonus = 42.;
            for w in &mut self.waves {
                if w.warn > 0. {
                    w.warn += 4.;
                }
            }
            self.toast("Finn marked the surf lane — extra warning time!");
        } else {
            for g in &mut self.gulls {
                if (g.x - x).hypot(g.y - y) < radius {
                    g.wob = 50.;
                }
            }
            self.toast("Mira's glow shooed the gulls and guides hatchlings!");
        }
        self.pulses.push(Pulse {
            x,
            y,
            radius,
            left: duration,
            keeper: guardian,
        });
        self.ability_cooldowns[slot] = 36.;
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
                self.toast("That’s it! Guide the hatchlings to the sea.")
            }
        }
    }
    fn click(&mut self, x: f32, y: f32, player: usize) {
        let slot = self.player_slot(player);
        if self.tutorial && !self.running {
            if hit(x, y, 390., 350., 220., 55.) {
                self.running = true;
                self.tutorial = true;
                self.step = 0;
                self.toast("Tap a glowing shell patch to collect shells.")
            } else if hit(x, y, 406., 417., 188., 38.) {
                self.running = true;
                self.tutorial = false
            }
            return;
        }
        if self.over {
            if hit(x, y, 390., 380., 220., 56.) {
                *self = Game::new(self.seed.wrapping_add(7919));
                self.tutorial = false;
                self.running = true;
            }
            return;
        }
        if hit(x, y, 865., 82., 122., 39.) {
            self.paused = !self.paused;
            self.toast(if self.paused {
                "Shore paused."
            } else {
                "Back to the shore!"
            });
            return;
        }
        if !self.debug_open && hit(x, y, 12., 82., 112., 39.) {
            self.debug_open = true;
            return;
        }
        if (82. ..121.).contains(&y) && !self.debug_open {
            return;
        }
        if self.debug_open {
            if hit(x, y, 710., 82., 140., 39.) {
                self.debug_open = false;
                return;
            }
            if hit(x, y, 12., 82., 178., 39.) {
                self.speed = if self.speed == 1. {
                    2.
                } else if self.speed == 2. {
                    4.
                } else {
                    1.
                };
                return;
            }
            if hit(x, y, 199., 82., 92., 39.) {
                self.time = (self.time + 30.).min(MATCH_LENGTH);
                return;
            }
            if hit(x, y, 296., 82., 74., 39.) {
                self.spawn_wave();
                return;
            }
            if hit(x, y, 375., 82., 220., 39.) {
                self.players = (self.players % 4) + 1;
                self.toast(&format!("{} local players share this shore", self.players));
                return;
            }
        }
        if (82. ..121.).contains(&y) {
            return;
        }
        if y > 565. {
            if hit(x, y, 650., 568., 340., 74.) {
                if self.inv[0] < 3 {
                    self.toast(&format!("Collect {} more shells first.", 3 - self.inv[0]));
                    return;
                }
                self.selected[slot] = Some(Plan::Channel);
                self.lantern_modes[slot] = false;
                self.ping_modes[slot] = false;
                self.ability_modes[slot] = false;
                self.toast("Path selected. Tap the beach to guide hatchlings.");
                return;
            }
            return;
        }
        if self.ability_modes[slot] {
            self.activate_keeper_ability(x, y, player);
            self.ability_modes[slot] = false;
            return;
        }
        if self.ping_modes[slot] {
            self.pings.push(Ping {
                x,
                y,
                age: 0.,
                player: slot,
            });
            self.ping_modes[slot] = false;
            self.toast("Blueprint ping shared with the team.");
            self.lesson(5);
            return;
        }
        if self.lantern_modes[slot] {
            if self.inv[0] >= 4 {
                self.inv[0] -= 4;
                let r = if self.guardian_for(player) == 2 {
                    106.
                } else {
                    82.
                };
                self.lanterns.push((x, y, r));
                self.lesson(4);
                self.toast("Glow placed — a safe little shore light.")
            } else {
                self.toast("Gather 4 shells first.")
            }
            self.lantern_modes[slot] = false;
            return;
        }
        if let Some(i) = self
            .patches
            .iter()
            .position(|p| p.qty > 0 && (p.x - x).hypot(p.y - y) < 27.)
        {
            let take = self.patches[i]
                .qty
                .min(if self.guardian_for(player) == 2 { 3 } else { 2 });
            self.patches[i].qty -= take;
            self.inv[0] += take;
            self.lesson(1);
            self.toast("Shells collected. Build Path is ready.");
            return;
        }
        if let Some(b) = self
            .builds
            .iter_mut()
            .find(|b| b.plan == Plan::Channel && (b.x - x).hypot(b.y - y) < 32.)
        {
            if b.build > 0. {
                self.toast("Give this path a moment to finish.");
            } else if b.hp < b.max && self.inv[0] >= 1 {
                self.inv[0] -= 1;
                b.hp = (b.hp + 20.).min(b.max);
                self.toast("Path repaired. It can take another wave.");
            } else if b.hp >= b.max {
                self.toast("This path is holding. Save shells for another tile.");
            } else if self.inv[0] < 1 {
                self.toast("Collect 1 shell to repair this path.");
            }
            return;
        }
        if let Some(plan) = self.selected[slot] {
            if plan != Plan::Channel {
                self.toast("The path is your only build for now.");
                return;
            }
            if y < 215. || y > self.shore() - 12. {
                self.toast("Build on the dry, highlighted beach.");
                return;
            }
            let bx = ((x / GRID).floor() + 0.5) * GRID;
            let by = ((y / GRID).floor() + 0.5) * GRID;
            if self.builds.iter().any(|b| (b.x - bx).hypot(b.y - by) < 34.) {
                self.toast("That tile is occupied.");
                return;
            }
            let cost = plan.cost();
            if (0..3).any(|i| self.inv[i] < cost[i]) {
                self.toast("Collect more shells first.");
                return;
            }
            for i in 0..3 {
                self.inv[i] -= cost[i]
            }
            let guardian = self.guardian_for(player);
            let bonus = if (guardian == 0 && matches!(plan, Plan::Fortress | Plan::Wall))
                || (guardian == 1 && plan == Plan::Beacon)
                || (guardian == 2 && plan == Plan::Canopy)
            {
                2.
            } else {
                1.
            };
            let duration = match plan {
                Plan::Fortress => 4.,
                Plan::Wall => 3.,
                Plan::Channel => 3.5,
                Plan::Canopy => 3.,
                Plan::Beacon => 4.,
            } / bonus;
            self.builds.push(Build {
                x: bx,
                y: by,
                plan,
                hp: plan.hp(),
                max: plan.hp(),
                build: duration,
            });
            self.nav_version = self.nav_version.wrapping_add(1);
            if self
                .turtles
                .iter()
                .any(|t| t.active && self.route_for(t.x, t.y).is_empty())
            {
                self.builds.pop();
                for i in 0..3 {
                    self.inv[i] += cost[i];
                }
                self.nav_version = self.nav_version.wrapping_add(1);
                self.toast("That placement blocks the only safe hatchling route.");
                return;
            }
            self.selected[slot] = None;
            self.toast("Path placed. Hatchlings will follow it toward the water.");
            self.lesson(match plan {
                Plan::Channel => 2,
                Plan::Wall => 3,
                Plan::Beacon => 6,
                Plan::Canopy => 7,
                _ => 99,
            });
            return;
        }
        if let Some(t) = self
            .turtles
            .iter_mut()
            .find(|t| t.active && (t.x - x).hypot(t.y - y) < 22.)
        {
            t.speed += 2.;
            self.toast("A gentle nudge. Hatchling on its way!")
        }
    }
    fn update(&mut self, dt: f32) {
        if self.toast_time > 0. {
            self.toast_time -= dt
        }
        for p in &mut self.pings {
            p.age += dt
        }
        self.pings.retain(|p| p.age < 2.2);
        if self.over || !self.running || self.paused || self.tutorial {
            return;
        }
        let d = dt * self.speed;
        for splash in &mut self.splashes {
            splash.age += d;
        }
        self.splashes.retain(|splash| splash.age < 0.95);
        self.time = (self.time + d).min(MATCH_LENGTH);
        for cooldown in &mut self.ability_cooldowns {
            *cooldown = (*cooldown - d).max(0.);
        }
        self.signal_bonus = (self.signal_bonus - d).max(0.);
        self.streak_timer = (self.streak_timer - d).max(0.);
        if self.streak_timer == 0. {
            self.rescue_streak = 0;
        }
        for pulse in &mut self.pulses {
            pulse.left -= d;
        }
        self.pulses.retain(|p| p.left > 0.);
        self.wave_clock += d;
        self.brood += d;
        self.gull_clock += d;
        self.wind_clock += d;
        if self.wave_clock >= self.wave_period() {
            self.wave_clock = 0.;
            self.spawn_wave()
        }
        let brood = [24., 18., 12.][self.phase()];
        if self.brood >= brood && self.time < MATCH_LENGTH {
            self.brood = 0.;
            self.spawn_turtle();
            self.spawn_turtle()
        }
        if self.gull_clock > MATCH_LENGTH + 1. {
            self.gull_clock = 0.;
            self.spawn_gull()
        }
        if self.wind_clock > MATCH_LENGTH + 1. {
            self.wind_clock = 0.;
            let x = 150. + self.rand() * 700.;
            let y = 270. + self.rand() * 180.;
            let dir = if self.rand() < 0.5 { -1. } else { 1. };
            self.toast("A dune gust is shifting loose sand.");
            self.gusts.push(Gust {
                x,
                y,
                dir,
                left: 7.,
            });
            for b in &mut self.builds {
                if b.plan == Plan::Channel && (b.x - x).hypot(b.y - y) < 100. {
                    b.hp = (b.hp - 8.).max(0.)
                }
            }
        }
        for gust in &mut self.gusts {
            gust.x += gust.dir * 135. * d;
            gust.left -= d;
            for patch in &mut self.patches {
                if (patch.x - gust.x).hypot(patch.y - gust.y) < 48. {
                    patch.x = (patch.x + gust.dir * 7. * d).clamp(30., W - 30.);
                }
            }
        }
        self.gusts
            .retain(|g| g.left > 0. && g.x > -80. && g.x < W + 80.);
        for b in &mut self.builds {
            b.build = (b.build - d).max(0.)
        }
        let anchors: Vec<(f32, f32)> = self
            .builds
            .iter()
            .filter(|b| b.plan == Plan::Fortress)
            .map(|b| (b.x, b.y))
            .collect();
        let wave_shore = self.shore();
        let phase = self.phase();
        let mut remove = vec![];
        for (wi, w) in self.waves.iter_mut().enumerate() {
            if w.warn > 0. {
                w.warn = (w.warn - d).max(0.);
                if w.warn == 0. {
                    w.y = wave_shore + 24.;
                    w.prev = w.y
                }
                continue;
            }
            w.prev = w.y;
            w.y -= w.v * d;
            let power = [14., 19., 25.][phase];
            for (i, b) in self.builds.iter_mut().enumerate() {
                if w.hit.contains(&i)
                    || w.prev < b.y
                    || w.y > b.y
                    || (b.x - w.x).abs() > w.width * 0.5
                {
                    continue;
                }
                w.hit.insert(i);
                let shield = self
                    .lanterns
                    .iter()
                    .any(|(x, y, r)| (b.x - x).hypot(b.y - y) < *r);
                let tide_brace = self
                    .pulses
                    .iter()
                    .any(|p| p.keeper == 0 && (b.x - p.x).hypot(b.y - p.y) < p.radius);
                let anchor = anchors
                    .iter()
                    .any(|(x, y)| (*x - b.x).hypot(*y - b.y) < 58.);
                let mut mult = if tide_brace {
                    0.28
                } else if shield {
                    0.45
                } else if anchor {
                    0.65
                } else {
                    1.
                };
                if b.plan == Plan::Wall {
                    w.deflected = true;
                    mult *= 0.42;
                    let turn = if b.x <= w.x { 1. } else { -1. };
                    w.width = (w.width * 0.7).max(180.);
                    w.x = (w.x + turn * w.width * 0.38).clamp(w.width * 0.5, W - w.width * 0.5);
                }
                b.hp = (b.hp - power * mult).max(0.);
            }
            for p in &mut self.patches {
                if w.prev >= p.y && w.y <= p.y && (p.x - w.x).abs() < w.width * 0.5 {
                    p.qty = p.qty.saturating_sub(1)
                }
            }
            for t in &mut self.turtles {
                if t.active && w.prev >= t.y && w.y <= t.y && (t.x - w.x).abs() < w.width * 0.5 {
                    let safe = self
                        .lanterns
                        .iter()
                        .any(|(x, y, r)| (t.x - x).hypot(t.y - y) < *r);
                    if !safe {
                        t.stun = 1.2;
                        t.y = (t.y - 18.).max(218.);
                        w.stalled += 1;
                    }
                }
            }
            if w.y < 200. {
                remove.push(wi)
            }
        }
        let deflected = remove.iter().filter(|&&i| self.waves[i].deflected).count();
        let worn_plans = remove
            .iter()
            .map(|&i| self.waves[i].hit.len())
            .sum::<usize>();
        let stalled_turtles = remove.iter().map(|&i| self.waves[i].stalled).sum::<u32>();
        for i in remove.into_iter().rev() {
            self.waves.remove(i);
        }
        self.builds.retain(|b| b.hp > 0.);
        let path_advice = if self
            .builds
            .iter()
            .any(|b| b.plan == Plan::Channel && b.hp < b.max)
        {
            "Repair the glowing tile · 1 shell."
        } else {
            "Path broke · rebuild for 3 shells."
        };
        if deflected > 0 {
            self.inv[0] += deflected as u32;
            if stalled_turtles > 0 {
                self.toast(&format!(
                    "Surf turned; {} hatchling(s) delayed. +1 shell.",
                    stalled_turtles
                ));
            } else if deflected == 1 {
                self.toast("Surf turned! +1 shell for the team.");
            } else {
                self.toast("Surf turned! Shells added to the pool.");
            }
        } else if stalled_turtles > 0 && worn_plans > 0 {
            self.toast(&format!(
                "Wave delayed {}. {}",
                stalled_turtles, path_advice
            ));
        } else if stalled_turtles > 0 {
            self.toast(&format!(
                "Wave delayed {} turtles. Keep them moving.",
                stalled_turtles
            ));
        } else if worn_plans > 0 {
            self.toast(&format!("Wave hit your path. {}", path_advice));
        }
        for g in &mut self.gulls {
            g.x += g.dir * 31. * d;
            g.wob += d;
            let canopy_guard = self
                .builds
                .iter()
                .any(|b| b.plan == Plan::Canopy && (g.x - b.x).hypot(g.y - b.y) < 78.);
            if canopy_guard
                || self
                    .lanterns
                    .iter()
                    .any(|(x, y, r)| (g.x - x).hypot(g.y - y) < *r * 0.72)
            {
                g.wob = 50.;
                continue;
            }
            for t in &mut self.turtles {
                if t.active && (g.x - t.x).hypot(g.y - t.y) < 26. {
                    t.stun = 0.45;
                }
            }
            if g.x > 1030. || g.x < -30. {
                g.dir *= -1.
            }
            if (g.x as i32) % 271 == 0 {
                if let Some(b) = self
                    .builds
                    .iter_mut()
                    .filter(|b| b.plan == Plan::Channel)
                    .min_by(|a, b| (a.x - g.x).abs().total_cmp(&(b.x - g.x).abs()))
                {
                    b.hp = (b.hp - 5.).max(0.)
                }
            }
        }
        self.gulls.retain(|g| g.wob < 50.);
        let safe_shore = self.shore();
        for i in 0..self.turtles.len() {
            if !self.turtles[i].active {
                continue;
            }
            if self.turtles[i].stun > 0. {
                self.turtles[i].stun = (self.turtles[i].stun - d).max(0.);
                continue;
            }
            // Keep following the route until it changes. Re-snapping to the nearest grid
            // point every fraction of a second made hatchlings reverse at each waypoint.
            let needs_route =
                self.turtles[i].path.is_empty() || self.turtles[i].path_version != self.nav_version;
            if needs_route {
                let route = self.route_for(self.turtles[i].x, self.turtles[i].y);
                let t = &mut self.turtles[i];
                t.path = route;
                t.path_at = 0;
                t.path_version = self.nav_version;
            }
            let mut rescued_now = None;
            {
                let t = &mut self.turtles[i];
                t.wiggle += d * 4.;
                while t.path_at < t.path.len()
                    && (t.path[t.path_at].0 - t.x).hypot(t.path[t.path_at].1 - t.y) < 7.
                {
                    t.path_at += 1;
                }
                let target = t
                    .path
                    .get(t.path_at)
                    .copied()
                    .unwrap_or((500. + t.wiggle.sin() * 48., safe_shore + 62.));
                let guide = self
                    .lanterns
                    .iter()
                    .any(|(x, y, r)| (t.x - x).hypot(t.y - y) < *r);
                let boost = self
                    .builds
                    .iter()
                    .any(|b| b.plan == Plan::Channel && (b.x - t.x).hypot(b.y - t.y) < 36.);
                let rally = self
                    .pulses
                    .iter()
                    .any(|p| p.keeper == 2 && (p.x - t.x).hypot(p.y - t.y) < p.radius);
                let dx = target.0 - t.x;
                let dy = target.1 - t.y;
                let l = (dx * dx + dy * dy).sqrt().max(1.);
                let sp = t.speed
                    * if boost { 1.65 } else { 1. }
                    * if guide { 1.18 } else { 1. }
                    * if rally { 1.35 } else { 1. };
                t.x += dx / l * sp * d;
                t.y += dy / l * sp * d;
                // Let the whole hatchling cross the foam line before the rescue splash.
                if t.y >= safe_shore + 30. {
                    t.active = false;
                    rescued_now = Some((t.x, t.y));
                }
            }
            if let Some((x, y)) = rescued_now {
                self.rescued += 1;
                self.rescue_streak += 1;
                self.streak_timer = 18.;
                self.splashes.push(RescueSplash {
                    x,
                    y,
                    age: 0.,
                    big: false,
                });
                if self.rescue_streak % 5 == 0 {
                    self.inv[0] += 1;
                    if let Some(splash) = self.splashes.last_mut() {
                        splash.big = true;
                    }
                    self.toast("5 SAFE! +1 SHELL");
                }
                if self.rescued >= GOAL {
                    self.over = true;
                    self.won = true;
                    self.running = false;
                }
            }
        }
        if self.time >= MATCH_LENGTH {
            self.over = true;
            self.running = false;
            self.won = self.rescued >= GOAL
        }
    }
}

fn hit(x: f32, y: f32, bx: f32, by: f32, bw: f32, bh: f32) -> bool {
    x >= bx && x <= bx + bw && y >= by && y <= by + bh
}
fn color(hex: u32, a: f32) -> Color {
    Color::new(
        ((hex >> 16) & 255) as f32 / 255.,
        ((hex >> 8) & 255) as f32 / 255.,
        (hex & 255) as f32 / 255.,
        a,
    )
}
fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32, fill: Color) {
    let r = r.min(w * 0.5).min(h * 0.5);
    draw_rectangle(x + r, y, w - r * 2., h, fill);
    draw_rectangle(x, y + r, w, h - r * 2., fill);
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
    rounded_rect(x, y + 3., w, h, r, color(0x173a42, 0.2));
    rounded_rect(x, y, w, h, r, edge);
    rounded_rect(x + 1., y + 1., w - 2., h - 2., (r - 1.).max(0.), fill);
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

fn pill(font: &Font, x: f32, y: f32, w: f32, h: f32, s: &str, active: bool) {
    let fill = if active {
        color(0xc8614d, 1.)
    } else {
        color(0x164e59, 0.93)
    };
    let edge = if active {
        color(0xffcf94, 0.9)
    } else {
        color(0xc6e7d6, 0.34)
    };
    soft_panel(x, y, w, h, 9., fill, edge);
    if active {
        draw_circle(x + 13., y + h * 0.5, 3., color(0xffe0a1, 1.));
        ui_text(font, s, x + 22., y + h * 0.66, 14., color(0xfff6dc, 1.));
    } else {
        ui_text(font, s, x + 11., y + h * 0.66, 14., color(0xe2f0df, 1.));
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
    let mut game = Game::new(0x71de2026);
    loop {
        let dt = get_frame_time().min(0.05);
        let sw = screen_width().max(1.);
        let sh = screen_height().max(1.);
        let sx = W / sw;
        let sy = H / sh;
        let cam = Camera2D {
            target: vec2(W / 2., H / 2.),
            zoom: vec2(2. / W, 2. / H),
            ..Default::default()
        };
        set_camera(&cam);
        let light_phase = if game.time < 60. {
            0
        } else if game.time < 120. {
            1
        } else if game.time < 450. {
            2
        } else {
            3
        };
        clear_background(color(0x214453, 1.));
        draw_texture_ex(
            &beach,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(W, H)),
                source: Some(Rect::new(104., 0., 1423., 923.)),
                ..Default::default()
            },
        );
        // The art remains sunset-warm while the upper sky shifts with match time.
        let (sky_tint, sky_alpha) = match light_phase {
            0 => (0xffdfa0, 0.035),
            1 => (0xf1846f, 0.08),
            2 => (0xb55d7a, 0.15),
            _ => (0x263c6d, 0.34),
        };
        draw_rectangle(0., 0., W, 210., color(sky_tint, sky_alpha));
        // A small nest marker at the safe dune edge.
        draw_ellipse(500., 248., 35., 12., 0., color(0x9e6644, 0.42));
        draw_ellipse(500., 245., 30., 8., 0., color(0xd09558, 0.95));
        for straw in 0..9 {
            let angle = straw as f32 * std::f32::consts::TAU / 9.;
            draw_line(
                500. + angle.cos() * 13.,
                245. + angle.sin() * 4.,
                500. + angle.cos() * 28.,
                245. + angle.sin() * 9.,
                1.5,
                color(0x9c6542, 0.85),
            );
        }
        for egg in [-9., 0., 9.] {
            draw_ellipse(500. + egg, 242., 5., 4., 0., color(0xfff0cf, 0.95));
        }
        for gust in &game.gusts {
            let fade = (gust.left / 7.).min(0.55);
            for strand in 0..4 {
                let y = gust.y + strand as f32 * 7.;
                draw_line(
                    gust.x,
                    y,
                    gust.x + gust.dir * 54.,
                    y - 5.,
                    2.,
                    color(0xfff0cf, fade),
                );
                draw_circle(
                    gust.x + gust.dir * (strand as f32 * 11.),
                    y + 8.,
                    2.5,
                    color(0xc79563, fade),
                );
            }
        }
        let shore = game.shore();
        draw_rectangle(0., shore, W, 75., color(0x0c6574, 1.));
        draw_rectangle(0., shore + 13., W, 62., color(0x14808a, 0.9));
        draw_rectangle(0., shore + 42., W, 34., color(0x23949a, 0.72));
        for j in 0..8 {
            let x = (j as f32 * 183. + game.time * (9. + j as f32 * 1.2)) % 1120. - 60.;
            let y = shore + 14. + j as f32 * 7.5;
            draw_ellipse(
                x,
                y,
                76.,
                3.6,
                0.,
                color(0xb5f7e9, 0.16 + (j % 3) as f32 * 0.035),
            );
            draw_line(x - 52., y, x + 38., y - 1., 1.5, color(0xd6fff3, 0.38));
        }
        // Foam scallops make the moving tide line feel soft and legible.
        for j in 0..34 {
            let x = j as f32 * 31. + (game.time * 8.).sin() * 5.;
            draw_ellipse(x, shore + 2., 17., 4.5, 0., color(0xc8fff1, 0.42));
        }
        draw_line(0., shore, W, shore, 2., color(0xf1fff1, 0.86));
        // Keep the placement grid quiet until a plan is selected.
        for c in 0..20 {
            for r in 0..8 {
                let x = c as f32 * GRID;
                let y = 250. + r as f32 * GRID;
                if y + GRID < shore
                    && (game.selected.iter().any(Option::is_some)
                        || game.lantern_modes.iter().any(|mode| *mode))
                {
                    draw_rectangle_lines(x, y, GRID, GRID, 0.8, color(0xfff0c0, 0.10));
                }
            }
        }
        for p in &game.patches {
            if p.qty > 0 {
                let cc = color(0xffd47b, 1.);
                draw_circle(p.x, p.y, 21., color(0xffd47b, 0.08));
                draw_circle_lines(p.x, p.y, 15., 1., color(0xffedb1, 0.62));
                draw_ellipse(p.x, p.y + 7., 13., 5., 0., color(0x674939, 0.18));
                draw_circle(p.x, p.y - 2., 10., cc);
                draw_circle(p.x - 2., p.y - 4., 3., color(0xffffff, 0.92));
                draw_circle(p.x + 3., p.y + 1., 2., color(0xffffff, 0.58));
                ui_text(
                    &font,
                    &p.qty.to_string(),
                    p.x + 13.,
                    p.y + 4.,
                    13.,
                    color(0x553f37, 1.),
                );
            }
        }
        for (x, y, r) in &game.lanterns {
            draw_circle(
                *x,
                *y,
                *r,
                color(
                    if game.guardian_for(0) == 2 {
                        0x9f8cff
                    } else {
                        0xffd06b
                    },
                    0.10,
                ),
            );
            draw_circle_lines(*x, *y, *r, 1.2, color(0xcafffc, 0.42));
            draw_circle(*x, *y, 10., color(0xbaf8eb, 0.85));
        }
        for b in &game.builds {
            let forming = b.build > 0.;
            match b.plan {
                Plan::Fortress => {
                    draw_circle(b.x, b.y, 23., color(0x9e704e, 0.25));
                    draw_circle(
                        b.x,
                        b.y - 3.,
                        20.,
                        color(0xe0aa60, if forming { 0.6 } else { 0.95 }),
                    );
                    draw_circle(b.x, b.y - 7., 10., color(0xfef0b0, 0.9));
                }
                Plan::Wall => {
                    draw_rectangle(
                        b.x - 23.,
                        b.y - 9.,
                        46.,
                        18.,
                        color(0xe7c994, if forming { 0.55 } else { 0.98 }),
                    );
                    for k in 0..4 {
                        draw_line(
                            b.x - 19. + k as f32 * 12.,
                            b.y - 7.,
                            b.x - 19. + k as f32 * 12.,
                            b.y + 7.,
                            2.,
                            color(0x95654d, 0.65),
                        );
                    }
                }
                Plan::Channel => {
                    draw_rectangle(
                        b.x - 22.,
                        b.y - 8.,
                        44.,
                        16.,
                        color(0x9c6346, if forming { 0.55 } else { 0.98 }),
                    );
                    draw_line(
                        b.x - 18.,
                        b.y - 3.,
                        b.x + 18.,
                        b.y - 3.,
                        2.,
                        color(0xffdda0, 0.8),
                    );
                }
                Plan::Canopy => {
                    draw_line(
                        b.x - 18.,
                        b.y + 10.,
                        b.x - 18.,
                        b.y - 7.,
                        4.,
                        color(0x966042, 0.95),
                    );
                    draw_line(
                        b.x + 18.,
                        b.y + 10.,
                        b.x + 18.,
                        b.y - 7.,
                        4.,
                        color(0x966042, 0.95),
                    );
                    draw_ellipse(
                        b.x,
                        b.y - 12.,
                        28.,
                        7.,
                        0.,
                        color(0xf1d6a1, if forming { 0.55 } else { 0.98 }),
                    );
                }
                Plan::Beacon => {
                    draw_line(b.x, b.y + 12., b.x, b.y - 13., 4., color(0xa87854, 0.98));
                    draw_circle(
                        b.x,
                        b.y - 15.,
                        7.,
                        color(0xa6fff1, if forming { 0.5 } else { 0.98 }),
                    );
                    draw_circle_lines(b.x, b.y - 15., 13., 1.5, color(0x9bfff0, 0.7));
                }
            }
            if b.plan == Plan::Channel && !forming && b.hp < b.max {
                let pulse = 0.62 + (get_time() as f32 * 5.).sin().abs() * 0.32;
                draw_circle_lines(b.x, b.y, 29., 3., color(0xff8c74, pulse));
                draw_triangle(
                    vec2(b.x - 5., b.y - 24.),
                    vec2(b.x + 5., b.y - 24.),
                    vec2(b.x, b.y - 17.),
                    color(0xff8c74, pulse),
                );
            }
            if forming {
                draw_arc(
                    b.x,
                    b.y - 25.,
                    13,
                    17.,
                    0.,
                    360. * (1. - b.build / 4.),
                    3.,
                    color(0xffefa3, 1.),
                );
            } else {
                draw_rectangle(
                    b.x - 20.,
                    b.y - 28.,
                    40. * (b.hp / b.max),
                    3.,
                    color(0x75d7aa, 0.9),
                );
            }
        }
        for pulse in &game.pulses {
            let tint = [0xffc878, 0x9cf4e5, 0xd2a4ff][pulse.keeper.min(2)];
            let alpha = (pulse.left / 14.).clamp(0.12, 0.58);
            draw_circle(pulse.x, pulse.y, pulse.radius, color(tint, alpha * 0.12));
            draw_circle_lines(
                pulse.x,
                pulse.y,
                pulse.radius * (1. + (get_time() as f32 * 2.).sin().abs() * 0.08),
                2.,
                color(tint, alpha),
            );
        }
        for w in &game.waves {
            if w.warn > 0. {
                let pulse = 0.58 + (get_time() as f32 * 5.).sin().abs() * 0.42;
                draw_rectangle(
                    w.x - w.width / 2.,
                    shore - 24.,
                    w.width,
                    shore - 4.,
                    color(0x51dacc, 0.12 + pulse * 0.08),
                );
                draw_line(
                    w.x - w.width / 2.,
                    shore - 22.,
                    w.x - w.width / 2.,
                    222.,
                    2.,
                    color(0x9ffff0, pulse * 0.72),
                );
                draw_line(
                    w.x + w.width / 2.,
                    shore - 22.,
                    w.x + w.width / 2.,
                    222.,
                    2.,
                    color(0x9ffff0, pulse * 0.72),
                );
                ui_text(
                    &font,
                    if game.signal_bonus > 0. {
                        "SURF LANE MARKED"
                    } else if game
                        .builds
                        .iter()
                        .any(|b| b.plan == Plan::Beacon && b.build <= 0.)
                    {
                        "BEACON FORECAST"
                    } else {
                        "SURF INCOMING"
                    },
                    w.x - 52.,
                    shore - 34.,
                    14.,
                    color(0xefffff, 1.),
                );
            } else {
                let now = get_time() as f32;
                let segments = 44;
                let left = w.x - w.width * 0.55;
                let step = w.width * 1.1 / segments as f32;
                for segment in 0..segments {
                    let x0 = left + segment as f32 * step;
                    let x1 = x0 + step;
                    let crest = |x: f32| {
                        w.y + (x * 0.035 + now * 3.8).sin() * 7.
                            + (x * 0.014 - now * 2.2).sin() * 4.
                    };
                    let y0 = crest(x0);
                    let y1 = crest(x1);
                    let depth = 26. + (now * 2.3 + segment as f32 * 0.7).sin().abs() * 8.;
                    draw_triangle(
                        vec2(x0, y0),
                        vec2(x1, y1),
                        vec2(x0, y0 + depth),
                        color(0x21a5a3, 0.9),
                    );
                    draw_triangle(
                        vec2(x1, y1),
                        vec2(x1, y1 + depth),
                        vec2(x0, y0 + depth),
                        color(0x16858f, 0.94),
                    );
                    if segment % 2 == 0 {
                        let phase = now * 5. + segment as f32 * 0.85;
                        draw_ellipse(
                            (x0 + x1) * 0.5,
                            (y0 + y1) * 0.5 - 2.,
                            step * (0.32 + phase.sin().abs() * 0.18),
                            3.2 + phase.cos().abs() * 2.2,
                            0.,
                            color(0xe6fff1, 0.72),
                        );
                    }
                }
                for bead in 0..8 {
                    let x = left + (bead as f32 + 0.5) * (w.width * 1.1 / 8.);
                    let y = w.y
                        + (x * 0.035 + now * 3.8).sin() * 7.
                        + (x * 0.014 - now * 2.2).sin() * 4.;
                    draw_circle(x, y + 2., 5.5, color(0x83eadb, 0.65));
                    draw_circle(x - 1., y, 3.2, color(0xf5fff0, 0.9));
                }
            }
        }
        for g in &game.gulls {
            let now = get_time() as f32;
            let bob = (g.wob * 5.).sin() * 2.5;
            let flap = (now * 9. + g.wob).sin() * 5.;
            let dir = if g.dir >= 0. { 1. } else { -1. };
            let feather = color(0x554f55, 0.95);
            draw_ellipse(g.x, g.y + bob, 10., 5.7, 0.08 * dir, color(0xfff7e5, 1.));
            draw_ellipse(
                g.x + dir * 5.,
                g.y + bob - 5.,
                5.5,
                5.2,
                0.,
                color(0xfff7e5, 1.),
            );
            // Broad, animated wings and split tail make the silhouette read as a gull at game scale.
            draw_triangle(
                vec2(g.x - 2. * dir, g.y + bob - 1.),
                vec2(g.x - 19. * dir, g.y + bob - 14. - flap),
                vec2(g.x - 10. * dir, g.y + bob + 3.),
                color(0xe3e0d5, 1.),
            );
            draw_triangle(
                vec2(g.x - 2. * dir, g.y + bob - 1.),
                vec2(g.x + 8. * dir, g.y + bob - 15. + flap),
                vec2(g.x + 9. * dir, g.y + bob + 3.),
                color(0xf2eee2, 1.),
            );
            draw_line(
                g.x - 16. * dir,
                g.y + bob - 10. - flap,
                g.x - 9. * dir,
                g.y + bob - 6.,
                2.,
                feather,
            );
            draw_line(
                g.x + 7. * dir,
                g.y + bob - 11. + flap,
                g.x + 11. * dir,
                g.y + bob - 5.,
                2.,
                feather,
            );
            draw_triangle(
                vec2(g.x + 10. * dir, g.y + bob - 6.),
                vec2(g.x + 18. * dir, g.y + bob - 4.),
                vec2(g.x + 11. * dir, g.y + bob - 2.),
                color(0xf2a64e, 1.),
            );
            draw_circle(g.x + 6.5 * dir, g.y + bob - 6.5, 1.1, color(0x263d47, 1.));
            draw_line(
                g.x - 8. * dir,
                g.y + bob + 4.,
                g.x - 14. * dir,
                g.y + bob + 8.,
                2.,
                color(0xfff7e5, 1.),
            );
            draw_line(
                g.x - 14. * dir,
                g.y + bob + 8.,
                g.x - 19. * dir,
                g.y + bob + 7.,
                1.5,
                color(0xf2a64e, 1.),
            );
        }
        for splash in &game.splashes {
            let progress = (splash.age / 0.95).clamp(0., 1.);
            let fade = 1. - progress;
            let scale = if splash.big { 1.35 } else { 1. };
            draw_ellipse(
                splash.x,
                splash.y + 7.,
                (12. + progress * 34.) * scale,
                5. + progress * 9.,
                0.,
                color(0x66e2d0, fade * 0.4),
            );
            for bit in 0..7 {
                let angle = bit as f32 * std::f32::consts::TAU / 7.;
                let radius = (10. + progress * 35.) * scale;
                let tint = if bit % 2 == 0 { 0xffd77e } else { 0x9cf3df };
                draw_circle(
                    splash.x + angle.cos() * radius,
                    splash.y + angle.sin() * radius * 0.55 - progress * 5.,
                    (3.2 - progress * 2.) * if splash.big { 1.15 } else { 1. },
                    color(tint, fade),
                );
            }
        }
        for t in &game.turtles {
            if !t.active {
                continue;
            }
            if let Some(next) = t.path.get(t.path_at) {
                draw_line(t.x, t.y, next.0, next.1, 1.3, color(0x9ff4e4, 0.24));
            }
            let bob = (t.wiggle * 2.).sin() * 2.;
            let paddle = (t.wiggle * 4.).sin() * 0.5;
            draw_ellipse(t.x, t.y + bob + 8., 13., 4., 0., color(0x334d4a, 0.16));
            draw_ellipse(
                t.x - 9.,
                t.y + bob + 5.,
                6.,
                3.5,
                -0.65 - paddle,
                color(0x66a982, 1.),
            );
            draw_ellipse(
                t.x + 7.,
                t.y + bob + 5.,
                6.,
                3.5,
                0.65 + paddle,
                color(0x66a982, 1.),
            );
            draw_ellipse(
                t.x - 9.,
                t.y + bob - 4.,
                5.5,
                3.2,
                0.65 + paddle,
                color(0x79b98c, 1.),
            );
            draw_ellipse(
                t.x + 7.,
                t.y + bob - 4.,
                5.5,
                3.2,
                -0.65 - paddle,
                color(0x79b98c, 1.),
            );
            draw_ellipse(t.x, t.y + bob, 13., 9., 0., color(0x286a5b, 1.));
            draw_ellipse(t.x, t.y + bob - 1., 9., 6., 0., color(0x81c797, 1.));
            draw_line(
                t.x - 5.,
                t.y + bob - 1.,
                t.x + 5.,
                t.y + bob - 1.,
                0.8,
                color(0x4e9275, 0.8),
            );
            draw_line(
                t.x,
                t.y + bob - 6.,
                t.x,
                t.y + bob + 4.,
                0.8,
                color(0x4e9275, 0.8),
            );
            draw_circle(t.x + 10., t.y + bob - 1., 5., color(0x9bd39f, 1.));
            draw_circle(t.x + 11., t.y + bob - 3., 1.35, color(0x143f4b, 1.));
            draw_circle(t.x + 13., t.y + bob + 1., 1.1, color(0xf3d29b, 0.9));
        }
        for p in &game.pings {
            let rad = 12. + p.age * 38.;
            draw_circle_lines(
                p.x,
                p.y,
                rad,
                2.,
                color(
                    [0xff8c74, 0x9ce8d6, 0xc9abff, 0xffdd8a][p.player % 4],
                    1. - p.age / 2.2,
                ),
            );
        }
        for (i, c) in game.cursors.iter().enumerate() {
            if let Some((x, y)) = c {
                draw_circle_lines(
                    *x,
                    *y,
                    12.,
                    2.,
                    color([0xff8c74, 0x9ce8d6, 0xc9abff, 0xffdd8a][i], 0.9),
                );
            }
        }
        let path_selected = game
            .selected
            .iter()
            .take(game.players)
            .any(|plan| *plan == Some(Plan::Channel));
        if game.tutorial && game.running && game.step == 1 {
            let pulse = 0.45 + (get_time() as f32 * 3.2).sin().abs() * 0.3;
            for y in [286., 314., 398., 426., 454., 482., 510., 538.] {
                if y < game.shore() - 24. {
                    draw_circle(500., y, 3., color(0xffe29a, pulse));
                }
            }
            rounded_rect(478., 337., 44., 18., 5., color(0xffd782, 0.36));
            draw_rectangle_lines(478., 337., 44., 18., 2., color(0xffedb1, 0.96));
            draw_triangle(
                vec2(494., 368.),
                vec2(506., 368.),
                vec2(500., 376.),
                color(0xffedb1, 0.92),
            );
        }
        if path_selected {
            let (mx, my) = mouse_position();
            let pointer = game
                .cursors
                .iter()
                .take(game.players)
                .flatten()
                .next()
                .copied()
                .unwrap_or((mx * sx, my * sy));
            if pointer.1 >= 250. && pointer.1 < game.shore() - 18. && pointer.1 < 565. {
                let gx = ((pointer.0 / GRID).floor() + 0.5) * GRID;
                let gy = ((pointer.1 / GRID).floor() + 0.5) * GRID;
                let open = game
                    .builds
                    .iter()
                    .all(|b| (b.x - gx).hypot(b.y - gy) >= 34.);
                rounded_rect(
                    gx - 21.,
                    gy - 8.,
                    42.,
                    16.,
                    5.,
                    color(if open { 0xffd782 } else { 0xf07668 }, 0.42),
                );
                draw_rectangle_lines(
                    gx - 21.,
                    gy - 8.,
                    42.,
                    16.,
                    2.,
                    color(if open { 0xffedb1 } else { 0xff8c74 }, 0.98),
                );
            }
        }
        if game.running || game.over {
            // Quiet, layered HUD: objective first; developer shortcuts stay tucked away.
            soft_panel(
                8.,
                7.,
                984.,
                62.,
                13.,
                color(0x123f49, 0.96),
                color(0xe8d5a9, 0.28),
            );
            draw_circle(32., 37., 17., color(0x276f70, 1.));
            draw_ellipse(31., 37., 8., 5., 0., color(0x9de0ac, 1.));
            draw_circle(37., 35., 4., color(0xb6e9ac, 1.));
            draw_circle(38., 34., 1., color(0x143f49, 1.));
            ui_text(&font, "TIDEKEEPERS", 57., 31., 20., color(0xffedc7, 1.));
            let phase = ["CALM SHORE", "RISING SURF", "HIGH TIDE"][game.phase()];
            let light_name = ["DAYLIGHT", "GOLDEN HOUR", "SUNSET", "BLUE HOUR"][light_phase];
            ui_text(&font, phase, 58., 50., 12., color(0xa8e4d5, 1.));
            ui_text(&font, light_name, 58., 63., 10., color(0xffcf91, 0.92));
            rounded_rect(290., 13., 238., 49., 11., color(0x0b343e, 0.62));
            ui_text(
                &font,
                &format_time(game.time),
                305.,
                38.,
                21.,
                color(0xffe4a9, 1.),
            );
            ui_text(
                &font,
                &format!("HIGH TIDE IN {}", format_time(MATCH_LENGTH - game.time)),
                369.,
                36.,
                13.,
                color(0xf2f2d9, 1.),
            );
            let surf_status = game
                .waves
                .iter()
                .filter(|wave| wave.warn > 0.)
                .min_by(|a, b| a.warn.total_cmp(&b.warn))
                .map(|wave| format!("IMPACT IN {:02}s", wave.warn.ceil() as u32))
                .unwrap_or_else(|| {
                    format!(
                        "SURF IN {:02}s",
                        (game.wave_period() - game.wave_clock).max(0.) as u32
                    )
                });
            ui_text(
                &font,
                &format!("{}", surf_status,),
                790.,
                27.,
                11.,
                color(0xbde9e3, 0.96),
            );
            ui_text(
                &font,
                &format!("RESCUED {:02} / {}", game.rescued, GOAL),
                790.,
                47.,
                12.,
                color(0xffe6a0, 1.),
            );
            rounded_rect(790., 54., 188., 6., 3., color(0x082f3a, 0.9));
            rounded_rect(
                790.,
                54.,
                188. * (game.rescued as f32 / GOAL as f32),
                6.,
                3.,
                color(0xf6bf69, 1.),
            );
            if game.rescue_streak > 0 {
                ui_text(
                    &font,
                    &format!("CHAIN {}/5", game.rescue_streak % 5),
                    908.,
                    47.,
                    10.,
                    color(0xffd58c, 0.95),
                );
            }
            if game.debug_open {
                pill(
                    &font,
                    12.,
                    82.,
                    178.,
                    39.,
                    if game.speed == 1. {
                        "SPEED 1×"
                    } else if game.speed == 2. {
                        "SPEED 2×"
                    } else {
                        "SPEED 4×"
                    },
                    false,
                );
                pill(&font, 199., 82., 92., 39., "+30 SEC", false);
                pill(&font, 296., 82., 74., 39., "WAVE", false);
                let players_label = if game.players < 4 {
                    format!("PLAYERS {} · ADD", game.players)
                } else {
                    "PLAYERS 4 · RESET".to_string()
                };
                pill(&font, 375., 82., 220., 39., &players_label, false);
                pill(&font, 710., 82., 140., 39., "CLOSE TOOLS", true);
            } else {
                pill(&font, 12., 82., 112., 39., "TOOLS", false);
            }
            pill(
                &font,
                865.,
                82.,
                122.,
                39.,
                if game.paused { "RESUME" } else { "PAUSE" },
                false,
            );
            soft_panel(
                8.,
                565.,
                984.,
                80.,
                13.,
                color(0x123f49, 0.98),
                color(0xe8d5a9, 0.24),
            );
            draw_circle(45., 604., 10., color(0xffdd91, 1.));
            let shell_label = if game.inv[0] == 1 {
                "1 SHELL".to_string()
            } else {
                format!("{} SHELLS", game.inv[0])
            };
            ui_text(&font, &shell_label, 66., 611., 19., color(0xffedc7, 1.));
            let damaged_path = game
                .builds
                .iter()
                .find(|b| b.plan == Plan::Channel && b.build <= 0. && b.hp < b.max);
            let path_label = if path_selected {
                "TAP LIT SAND TO PLACE PATH".to_string()
            } else if damaged_path.is_some() {
                "BUILD PATH".to_string()
            } else if game.inv[0] < 3 {
                format!("COLLECT {} MORE SHELLS", 3 - game.inv[0])
            } else {
                "BUILD PATH · 3 SHELLS".to_string()
            };
            pill(&font, 650., 568., 340., 74., &path_label, path_selected);
            let instruction = if damaged_path.is_some() {
                "Wave hit this path · tap the glowing tile to repair it (1 shell).".to_string()
            } else if path_selected {
                "Tap a lit beach tile to place your path.".to_string()
            } else if game.tutorial && game.step == 0 {
                "STEP 1 · Tap the glowing shell patch to collect 2 shells.".to_string()
            } else if game.tutorial && game.step == 1 {
                "STEP 2 · Build a path tile on the glowing route.".to_string()
            } else {
                "Tap a shell patch to gather · build a path · repair it after waves.".to_string()
            };
            soft_panel(
                215.,
                535.,
                570.,
                29.,
                9.,
                color(0x123f49, 0.86),
                color(0xe8d5a9, 0.32),
            );
            ui_text(&font, &instruction, 230., 554., 13., color(0xffefcf, 1.));
            if game.toast_time > 0. {
                soft_panel(
                    300.,
                    494.,
                    400.,
                    34.,
                    10.,
                    color(0x123f49, 0.96),
                    color(0xffdb9d, 0.58),
                );
                ui_text(&font, &game.toast, 318., 516., 14., color(0xffefcf, 1.));
            }
        }
        if game.tutorial && !game.running {
            draw_rectangle(0., 0., W, H, color(0x183746, 0.36));
            soft_panel(
                276.,
                148.,
                448.,
                360.,
                18.,
                color(0xfff0d3, 0.99),
                color(0xc98157, 0.88),
            );
            rounded_rect(294., 164., 5., 326., 2., color(0xd67a58, 0.85));
            ui_text(
                &font,
                "HELP 12 TURTLES REACH THE SEA",
                324.,
                194.,
                20.,
                color(0x185562, 1.),
            );
            ui_text(
                &font,
                "Collect shells. Build a path. Repair after waves.",
                326.,
                232.,
                15.,
                color(0x31575b, 1.),
            );
            ui_text(
                &font,
                "Beat the tide in a three-minute round.",
                326.,
                258.,
                15.,
                color(0x31575b, 1.),
            );
            draw_ellipse(500., 310., 15., 5., 0., color(0x806348, 0.18));
            draw_ellipse(491., 302., 6., 3.5, -0.45, color(0x79b98c, 1.));
            draw_ellipse(509., 302., 6., 3.5, 0.45, color(0x79b98c, 1.));
            draw_ellipse(491., 315., 6., 3.5, 0.45, color(0x79b98c, 1.));
            draw_ellipse(509., 315., 6., 3.5, -0.45, color(0x79b98c, 1.));
            draw_ellipse(500., 308., 13., 9., 0., color(0x286a5b, 1.));
            draw_ellipse(500., 307., 9., 6., 0., color(0x81c797, 1.));
            draw_circle(512., 307., 5., color(0x9bd39f, 1.));
            draw_circle(514., 305., 1.2, color(0x143f4b, 1.));
            pill(&font, 385., 350., 230., 55., "START QUICK LESSON", true);
            pill(&font, 406., 417., 188., 38., "SKIP · PLAY NOW", false);
        }
        if game.tutorial && game.running && game.step < 2 {
            let pulse = 0.48 + (get_time() as f32 * 4.).sin().abs() * 0.42;
            match game.step {
                0 => {
                    if let Some(patch) = game.patches.iter().find(|patch| patch.qty > 0) {
                        draw_circle_lines(patch.x, patch.y, 26., 3., color(0xffd271, pulse));
                        rounded_rect(
                            patch.x - 45.,
                            patch.y - 43.,
                            90.,
                            20.,
                            6.,
                            color(0x123f49, 0.94),
                        );
                        ui_text(
                            &font,
                            "TAP TO COLLECT",
                            patch.x - 38.,
                            patch.y - 29.,
                            11.,
                            color(0xffedc7, 1.),
                        );
                    }
                }
                1 => draw_rectangle_lines(648., 566., 344., 78., 3., color(0xffd271, pulse)),
                _ => {}
            }
        }
        if game.over {
            draw_rectangle(0., 0., W, H, color(0x0b3139, 0.76));
            soft_panel(
                300.,
                205.,
                400.,
                250.,
                18.,
                color(0xfff0d3, 0.99),
                color(0xc98157, 0.88),
            );
            ui_text(
                &font,
                if game.won {
                    "ALL TOGETHER, HOME!"
                } else {
                    "THE TIDE HAS TURNED"
                },
                344.,
                262.,
                23.,
                color(0x185562, 1.),
            );
            ui_text(
                &font,
                &format!("{} hatchlings reached the ocean", game.rescued),
                354.,
                306.,
                16.,
                color(0x31575b, 1.),
            );
            pill(&font, 390., 366., 220., 54., "NEW SHORE", true);
        }
        // Mouse and touch input are mapped to the same shared shore; touch index gives distinct keeper cursors.
        if is_mouse_button_pressed(MouseButton::Left) {
            let p = mouse_position();
            game.click(p.0 * sx, p.1 * sy, 0)
        }
        let touches = touches();
        for t in touches.iter() {
            let player = t.id as usize % game.players.max(1);
            if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                game.cursors[player] = None;
            } else {
                game.cursors[player] = Some((t.position.x * sx, t.position.y * sy));
            }
            if t.phase == TouchPhase::Started {
                game.click(t.position.x * sx, t.position.y * sy, player);
            }
        }
        if is_key_pressed(KeyCode::Space) {
            game.paused = !game.paused
        }
        if is_key_pressed(KeyCode::W) {
            game.spawn_wave()
        }
        game.update(dt);
        next_frame().await;
    }
}
fn format_time(t: f32) -> String {
    let s = t.max(0.) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}
