use macroquad::prelude::*;
use std::collections::HashSet;

const W: f32 = 1000.0;
const H: f32 = 650.0;
const GRID: f32 = 48.0;
const GOAL: u32 = 56;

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
            Self::Channel => [1, 6, 2],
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
    level: u8,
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
    path_timer: f32,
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
    kind: usize,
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
    demo: bool,
    demo_finished: bool,
    demo_clock: f32,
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
            inv: [10, 10, 6],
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
            demo: false,
            demo_finished: false,
            demo_clock: 0.,
            speed: 1.,
            paused: false,
            debug_open: false,
            cursors: vec![None; 4],
            nav_version: 0,
            rescue_streak: 0,
            streak_timer: 0.,
        };
        for _ in 0..7 {
            g.spawn_turtle();
        }
        let types = [0, 1, 2, 0, 2, 1, 0, 1, 2, 0, 1, 2];
        for k in types.iter() {
            let x = 90. + g.rand() * 820.;
            let y = 260. + g.rand() * 235.;
            let qty = 4 + (g.rand() * 3.) as u32;
            g.patches.push(Patch {
                x,
                y,
                kind: *k,
                qty,
            });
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
        if self.time < 180. {
            0
        } else if self.time < 360. {
            1
        } else {
            2
        }
    }
    fn tide(&self) -> f32 {
        let t = self.time;
        if t < 180. {
            0.08 + 0.34 * t / 180.
        } else if t < 360. {
            0.42 + 0.35 * (t - 180.) / 180.
        } else {
            0.77 + 0.23 * (t - 360.) / 120.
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
            path_timer: 0.,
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
        let sequence = [0, 1, 2];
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
        if self.demo_finished {
            if hit(x, y, 370., 379., 260., 52.) {
                *self = Game::new(self.seed.wrapping_add(7919));
                self.tutorial = false;
                self.running = true;
            } else if hit(x, y, 400., 438., 200., 40.) {
                *self = Game::new(self.seed);
            }
            return;
        }
        if self.demo && hit(x, y, 820., 535., 160., 29.) {
            self.demo = false;
            self.demo_finished = true;
            self.paused = true;
            return;
        }
        if self.demo {
            return;
        }
        if self.tutorial && !self.running {
            if hit(x, y, 390., 350., 220., 55.) {
                self.running = true;
                self.tutorial = false;
                self.demo = true;
                self.demo_clock = 0.;
                self.step = 0;
                self.speed = 2.5;
                self.toast("Auto-demo starting: watch the shore build itself.")
            } else if hit(x, y, 406., 417., 188., 38.) {
                self.running = true;
                self.tutorial = false
            }
            return;
        }
        if self.tutorial && self.running && hit(x, y, 406., 253., 188., 38.) {
            self.tutorial = false;
            self.toast("Tutorial skipped. Guide the hatchlings to the sea!");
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
            if hit(x, y, 650., 82., 82., 39.) {
                self.ping_modes[slot] = true;
                self.ability_modes[slot] = false;
                self.selected[slot] = None;
                self.lantern_modes[slot] = false;
            } else if hit(x, y, 738., 82., 120., 39.) {
                if self.ability_cooldowns[slot] <= 0. {
                    self.ability_modes[slot] = true;
                    self.selected[slot] = None;
                    self.lantern_modes[slot] = false;
                    self.ping_modes[slot] = false;
                    self.toast("Tap a shore tile to focus your keeper ability.");
                } else {
                    self.toast(&format!(
                        "Ability recharges in {}s.",
                        self.ability_cooldowns[slot].ceil() as u32
                    ));
                }
            }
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
                self.time = (self.time + 60.).min(480.);
                return;
            }
            if hit(x, y, 296., 82., 74., 39.) {
                self.spawn_wave();
                return;
            }
            if hit(x, y, 375., 82., 80., 39.) {
                self.spawn_gull();
                return;
            }
            if hit(x, y, 460., 82., 82., 39.) {
                self.ping_modes[slot] = true;
                self.ability_modes[slot] = false;
                self.selected[slot] = None;
                self.lantern_modes[slot] = false;
                return;
            }
            if hit(x, y, 550., 82., 134., 39.) {
                if self.ability_cooldowns[slot] <= 0. {
                    self.ability_modes[slot] = true;
                    self.selected[slot] = None;
                    self.lantern_modes[slot] = false;
                    self.ping_modes[slot] = false;
                    self.toast("Tap a shore tile to focus your keeper ability.");
                } else {
                    self.toast(&format!(
                        "Ability recharges in {}s.",
                        self.ability_cooldowns[slot].ceil() as u32
                    ));
                }
                return;
            }
        }
        if (82. ..121.).contains(&y) {
            return;
        }
        if y > 565. && x < 156. {
            self.players = (self.players % 4) + 1;
            self.toast(&format!("{} keepers on the shared shore", self.players));
            return;
        }
        if y > 565. {
            if hit(x, y, 160., 568., 130., 74.) {
                let slot = self.player_slot(player);
                self.guardians[slot] = 0;
                self.toast(&format!(
                    "Keeper {} chose Coralie: repair and brace.",
                    slot + 1
                ));
                self.lesson(0);
                return;
            }
            if hit(x, y, 294., 568., 130., 74.) {
                let slot = self.player_slot(player);
                self.guardians[slot] = 1;
                self.toast(&format!("Keeper {} chose Finn: surf forecast.", slot + 1));
                self.lesson(0);
                return;
            }
            if hit(x, y, 428., 568., 130., 74.) {
                let slot = self.player_slot(player);
                self.guardians[slot] = 2;
                self.toast(&format!(
                    "Keeper {} chose Mira: gather and guide.",
                    slot + 1
                ));
                self.lesson(0);
                return;
            }
            if hit(x, y, 565., 568., 74., 74.) {
                self.selected[slot] = Some(Plan::Fortress);
                self.lantern_modes[slot] = false;
                self.ping_modes[slot] = false;
                self.ability_modes[slot] = false;
                return;
            }
            if hit(x, y, 639., 568., 74., 74.) {
                self.selected[slot] = Some(Plan::Wall);
                self.lantern_modes[slot] = false;
                self.ping_modes[slot] = false;
                self.ability_modes[slot] = false;
                return;
            }
            if hit(x, y, 713., 568., 74., 74.) {
                self.selected[slot] = Some(Plan::Channel);
                self.lantern_modes[slot] = false;
                self.ping_modes[slot] = false;
                self.ability_modes[slot] = false;
                return;
            }
            if hit(x, y, 787., 568., 74., 74.) {
                self.selected[slot] = Some(Plan::Canopy);
                self.lantern_modes[slot] = false;
                self.ping_modes[slot] = false;
                self.ability_modes[slot] = false;
                return;
            }
            if hit(x, y, 861., 568., 74., 74.) {
                self.selected[slot] = Some(Plan::Beacon);
                self.lantern_modes[slot] = false;
                self.ping_modes[slot] = false;
                self.ability_modes[slot] = false;
                return;
            }
            if hit(x, y, 935., 568., 55., 74.) {
                self.lantern_modes[slot] = true;
                self.selected[slot] = None;
                self.ping_modes[slot] = false;
                self.ability_modes[slot] = false;
                return;
            }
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
            if self.inv[2] >= 4 {
                self.inv[2] -= 4;
                let r = if self.guardian_for(player) == 2 {
                    106.
                } else {
                    82.
                };
                self.lanterns.push((x, y, r));
                self.lesson(4);
                self.toast("Bubble lantern placed — a safe little glow.")
            } else {
                self.toast("Gather 4 starlight sand first.")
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
            self.inv[self.patches[i].kind] += take;
            self.lesson(1);
            self.toast("Supplies added to the shared pool!");
            return;
        }
        if let Some(plan) = self.selected[slot] {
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
                self.toast("The shared pool needs more supplies.");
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
                level: 1,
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
            self.toast("Blueprint set — it will form over a moment.");
            self.lesson(match plan {
                Plan::Channel => 2,
                Plan::Wall => 3,
                Plan::Beacon => 6,
                Plan::Canopy => 7,
                _ => 99,
            });
            return;
        }
        if let Some(b) = self
            .builds
            .iter_mut()
            .find(|b| (b.x - x).hypot(b.y - y) < 32.)
        {
            if b.build > 0. {
                return;
            }
            if self.inv[1] >= 2 && self.inv[2] >= 1 && b.level < 3 {
                self.inv[1] -= 2;
                self.inv[2] -= 1;
                b.level += 1;
                b.max += 32.;
                b.hp = (b.hp + 20.).min(b.max);
                self.toast("Shore plan reinforced.")
            }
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
        if self.demo {
            self.demo_clock += dt;
            if self.step == 0 && self.demo_clock >= 0.8 {
                self.guardians[0] = 0;
                self.step = 1;
            } else if self.step == 1 && self.demo_clock >= 2.5 {
                let gift = self
                    .patches
                    .iter()
                    .position(|patch| patch.kind == 1 && patch.qty > 0)
                    .or_else(|| self.patches.iter().position(|patch| patch.qty > 0));
                if let Some(i) = gift {
                    let take = self.patches[i].qty.min(2);
                    self.patches[i].qty -= take;
                    self.inv[self.patches[i].kind] += take;
                }
                self.step = 2;
            } else if self.step == 2 && self.demo_clock >= 5.2 {
                let plan = Plan::Channel;
                let cost = plan.cost();
                for (pool, amount) in self.inv.iter_mut().zip(cost) {
                    *pool = pool.saturating_sub(amount);
                }
                self.builds.push(Build {
                    x: 504.,
                    y: 360.,
                    plan,
                    hp: plan.hp(),
                    max: plan.hp(),
                    level: 1,
                    build: 0.,
                });
                self.nav_version = self.nav_version.wrapping_add(1);
                self.step = 3;
            } else if self.step == 3 && self.demo_clock >= 8.3 {
                let plan = Plan::Wall;
                let cost = plan.cost();
                for (pool, amount) in self.inv.iter_mut().zip(cost) {
                    *pool = pool.saturating_sub(amount);
                }
                self.builds.push(Build {
                    x: 504.,
                    y: 456.,
                    plan,
                    hp: plan.hp(),
                    max: plan.hp(),
                    level: 1,
                    build: 0.,
                });
                self.nav_version = self.nav_version.wrapping_add(1);
                if let Some(turtle) = self.turtles.iter_mut().find(|turtle| turtle.active) {
                    turtle.speed = 48.;
                    turtle.path = vec![
                        (504., 312.),
                        (504., 360.),
                        (456., 408.),
                        (456., 456.),
                        (456., 504.),
                        (456., 552.),
                        (456., 600.),
                    ];
                    turtle.path_at = 0;
                    turtle.path_timer = 24.;
                    turtle.path_version = self.nav_version;
                }
                self.step = 4;
            } else if self.step == 4 && self.demo_clock >= 11.5 {
                self.spawn_wave();
                if let Some(wave) = self.waves.last_mut() {
                    wave.x = 500.;
                    wave.warn = 2.5;
                }
                self.step = 5;
            }
        }
        if self.over || !self.running || self.paused || self.tutorial {
            return;
        }
        let d = dt * self.speed;
        for splash in &mut self.splashes {
            splash.age += d;
        }
        self.splashes.retain(|splash| splash.age < 0.95);
        self.time = (self.time + d).min(480.);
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
        if self.brood >= brood && self.time < 480. {
            self.brood = 0.;
            self.spawn_turtle();
            self.spawn_turtle()
        }
        if self.gull_clock > if self.phase() == 2 { 34. } else { 52. } {
            self.gull_clock = 0.;
            self.spawn_gull()
        }
        if self.wind_clock > if self.phase() == 2 { 43. } else { 56. } {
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
        if deflected > 0 {
            self.inv[2] += deflected as u32;
            if stalled_turtles > 0 {
                self.toast(&format!(
                    "Surf turned; {} hatchling(s) delayed. +1 Starlight Sand.",
                    stalled_turtles
                ));
            } else if deflected == 1 {
                self.toast("Shell-Wall turned the surf! +1 Starlight Sand.");
            } else {
                self.toast("Surf turned! +Starlight Sand for the team.");
            }
        } else if stalled_turtles > 0 && worn_plans > 0 {
            self.toast(&format!(
                "Surf delayed {} hatchling(s) and wore down {} plan(s). Repair and guide them on.",
                stalled_turtles, worn_plans
            ));
        } else if stalled_turtles > 0 {
            self.toast(&format!(
                "Surf pushed back {} hatchling(s). Clear the route and guide them on.",
                stalled_turtles
            ));
        } else if worn_plans > 0 {
            self.toast(&format!(
                "Surf wore down {} shore plan(s). Repair or reinforce before the next wave.",
                worn_plans
            ));
        }
        self.builds.retain(|b| b.hp > 0.);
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
            let needs_route = self.turtles[i].path_timer <= d
                || self.turtles[i].path_version != self.nav_version
                || self.turtles[i].path_at >= self.turtles[i].path.len();
            if needs_route {
                let route = self.route_for(self.turtles[i].x, self.turtles[i].y);
                let t = &mut self.turtles[i];
                t.path = route;
                t.path_at = 0;
                t.path_timer = 0.7;
                t.path_version = self.nav_version;
            }
            let mut rescued_now = None;
            {
                let t = &mut self.turtles[i];
                t.wiggle += d * 4.;
                t.path_timer -= d;
                while t.path_at < t.path.len()
                    && (t.path[t.path_at].0 - t.x).hypot(t.path[t.path_at].1 - t.y) < 7.
                {
                    t.path_at += 1;
                }
                let target = t
                    .path
                    .get(t.path_at)
                    .copied()
                    .unwrap_or((500. + t.wiggle.sin() * 48., 605.));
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
                if t.y >= safe_shore - 4. {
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
                    self.inv[2] += 1;
                    if let Some(splash) = self.splashes.last_mut() {
                        splash.big = true;
                    }
                    self.toast("5 SAFE! +1 STARLIGHT SAND");
                }
                if self.rescued >= GOAL {
                    self.over = true;
                    self.won = true;
                    self.running = false;
                }
            }
        }
        if self.time >= 480. {
            self.over = true;
            self.running = false;
            self.won = self.rescued >= GOAL
        }
        if self.demo && self.demo_clock >= 22. && (self.rescued > 0 || self.demo_clock >= 36.) {
            self.demo = false;
            self.demo_finished = true;
            self.paused = true;
            self.speed = 1.;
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
        let light_phase = if game.time < 180. {
            0
        } else if game.time < 360. {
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
        ui_text(&font, "NEST", 520., 247., 12., color(0x80513b, 0.85));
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
                let cc = [
                    color(0x9de7d8, 1.),
                    color(0xb57b53, 1.),
                    color(0xead4ff, 1.),
                ][p.kind];
                draw_circle(
                    p.x,
                    p.y,
                    21.,
                    color([0x71d7c9, 0xbe9168, 0xcab3ef][p.kind], 0.08),
                );
                draw_circle_lines(
                    p.x,
                    p.y,
                    15.,
                    1.,
                    color([0xb8fff1, 0xe4c6a0, 0xf1ddff][p.kind], 0.42),
                );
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
        let phase = ["LOW EBB", "SWELLING SURF", "GOLDEN SURGE"][game.phase()];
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
            &format!("HIGH TIDE IN {}", format_time(480. - game.time)),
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
            &format!(
                "{}  ·  GULL {:02}s",
                surf_status,
                (if game.phase() == 2 { 34. } else { 52. } - game.gull_clock).max(0.) as u32
            ),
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
        draw_circle(551., 27., 4., color(0x89e1d1, 1.));
        ui_text(
            &font,
            &format!("GLASS {}", game.inv[0]),
            562.,
            31.,
            12.,
            color(0xd7f1dc, 1.),
        );
        draw_circle(641., 27., 4., color(0xd69a68, 1.));
        ui_text(
            &font,
            &format!("WOOD {}", game.inv[1]),
            652.,
            31.,
            12.,
            color(0xf3dfc0, 1.),
        );
        draw_circle(728., 27., 4., color(0xe2c9f3, 1.));
        ui_text(
            &font,
            &format!("STAR {}", game.inv[2]),
            739.,
            31.,
            12.,
            color(0xf0e4fb, 1.),
        );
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
            pill(&font, 199., 82., 92., 39., "+60 SEC", false);
            pill(&font, 296., 82., 74., 39., "WAVE", false);
            pill(&font, 375., 82., 80., 39., "GULL", false);
            pill(&font, 460., 82., 82., 39., "PING", false);
            let ability_label = if game.ability_modes.iter().any(|mode| *mode) {
                "TAP THE SHORE"
            } else if game
                .ability_cooldowns
                .iter()
                .any(|cooldown| *cooldown <= 0.)
            {
                "Q ABILITY · READY"
            } else {
                "Q RECHARGING"
            };
            pill(
                &font,
                550.,
                82.,
                134.,
                39.,
                ability_label,
                game.ability_modes.iter().any(|mode| *mode),
            );
            pill(&font, 710., 82., 140., 39., "CLOSE TOOLS", true);
        } else {
            pill(&font, 12., 82., 112., 39., "TOOLS", false);
            pill(
                &font,
                650.,
                82.,
                82.,
                39.,
                "PING",
                game.ping_modes.iter().any(|mode| *mode),
            );
            let ability_label = if game.ability_modes.iter().any(|mode| *mode) {
                "TAP A TILE"
            } else if game
                .ability_cooldowns
                .iter()
                .any(|cooldown| *cooldown <= 0.)
            {
                "ABILITY READY"
            } else {
                "RECHARGING"
            };
            pill(
                &font,
                738.,
                82.,
                120.,
                39.,
                ability_label,
                game.ability_modes.iter().any(|mode| *mode),
            );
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
        draw_line(557., 575., 557., 637., 1., color(0xd6e4cf, 0.24));
        pill(
            &font,
            10.,
            568.,
            142.,
            74.,
            &format!("KEEPERS {} / 4", game.players),
            false,
        );
        pill(
            &font,
            160.,
            568.,
            128.,
            74.,
            "CORALIE",
            game.guardian_for(0) == 0,
        );
        pill(
            &font,
            294.,
            568.,
            128.,
            74.,
            "FINN",
            game.guardian_for(0) == 1,
        );
        pill(
            &font,
            428.,
            568.,
            128.,
            74.,
            "MIRA",
            game.guardian_for(0) == 2,
        );
        for player in 0..game.players {
            let center = [224., 358., 492.][game.guardian_for(player)];
            draw_circle(
                center - 18. + player as f32 * 9.,
                576.,
                3.5,
                color([0xff8c74, 0x9ce8d6, 0xc9abff, 0xffdd8a][player], 1.),
            );
        }
        ui_text(&font, "TIDE MASON", 172., 632., 9., color(0xe4d7bd, 0.86));
        ui_text(&font, "DRIFT-WRIGHT", 306., 632., 9., color(0xe4d7bd, 0.86));
        ui_text(&font, "DUNE WEAVER", 440., 632., 9., color(0xe4d7bd, 0.86));
        pill(
            &font,
            565.,
            568.,
            74.,
            74.,
            "FORT",
            game.selected[0] == Some(Plan::Fortress),
        );
        pill(
            &font,
            639.,
            568.,
            74.,
            74.,
            "SHELL",
            game.selected[0] == Some(Plan::Wall),
        );
        pill(
            &font,
            713.,
            568.,
            74.,
            74.,
            "PATH",
            game.selected[0] == Some(Plan::Channel),
        );
        pill(
            &font,
            787.,
            568.,
            74.,
            74.,
            "COVER",
            game.selected[0] == Some(Plan::Canopy),
        );
        pill(
            &font,
            861.,
            568.,
            74.,
            74.,
            "BEACON",
            game.selected[0] == Some(Plan::Beacon),
        );
        pill(&font, 935., 568., 55., 74., "GLOW", game.lantern_modes[0]);
        for player in 0..game.players {
            let x = if let Some(plan) = game.selected[player] {
                match plan {
                    Plan::Fortress => 602.,
                    Plan::Wall => 676.,
                    Plan::Channel => 750.,
                    Plan::Canopy => 824.,
                    Plan::Beacon => 898.,
                }
            } else if game.lantern_modes[player] {
                962.
            } else {
                continue;
            };
            draw_circle(
                x - 22. + player as f32 * 8.,
                576.,
                3.5,
                color([0xff8c74, 0x9ce8d6, 0xc9abff, 0xffdd8a][player], 1.),
            );
        }
        let instruction = if game.ability_modes[0] {
            "Choose a tile for your guardian ability.".to_string()
        } else if game.lantern_modes[0] {
            "Bubble-Lantern · 4 Starlight Sand · protects and guides nearby.".to_string()
        } else if let Some(plan) = game.selected[0] {
            let c = plan.cost();
            match plan {
                Plan::Fortress => format!(
                    "ANCHOR · Glass {} / Wood {} / Star {} · shelters nearby plans",
                    c[0], c[1], c[2]
                ),
                Plan::Wall => format!(
                    "SHELL WALL · Glass {} / Wood {} / Star {} · turns breaking surf",
                    c[0], c[1], c[2]
                ),
                Plan::Channel => format!(
                    "DRIFTWOOD PATH · Glass {} / Wood {} / Star {} · hatchlings hurry",
                    c[0], c[1], c[2]
                ),
                Plan::Canopy => format!(
                    "SHELL CANOPY · Glass {} / Wood {} / Star {} · keeps gulls away",
                    c[0], c[1], c[2]
                ),
                Plan::Beacon => format!(
                    "TIDE BEACON · Glass {} / Wood {} / Star {} · warns early of surf",
                    c[0], c[1], c[2]
                ),
            }
        } else {
            match game.guardian_for(0) {
                0 => "Coralie repairs nearby plans and builds Shell-Walls faster.".to_string(),
                1 => "Finn marks surf early and builds Tide-Beacons faster.".to_string(),
                _ => "Mira shooes gulls, rallies turtles and gathers extra gifts.".to_string(),
            }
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
        if game.tutorial && (!game.running || game.step < 3) {
            if game.running {
                soft_panel(
                    320.,
                    142.,
                    360.,
                    162.,
                    16.,
                    color(0xfff0d3, 0.98),
                    color(0xc98157, 0.88),
                );
            } else {
                draw_rectangle(0., 0., W, H, color(0x183746, 0.34));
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
                draw_circle(680., 180., 10., color(0xf4c674, 0.65));
            }
            if !game.running {
                ui_text(
                    &font,
                    "GUIDE HATCHLINGS BEFORE HIGH TIDE",
                    324.,
                    194.,
                    20.,
                    color(0x185562, 1.),
                );
                ui_text(
                    &font,
                    "Watch a short demo: the shore plays itself.",
                    326.,
                    232.,
                    16.,
                    color(0x31575b, 1.),
                );
                ui_text(
                    &font,
                    "We explain the game words as they appear.",
                    314.,
                    261.,
                    15.,
                    color(0x31575b, 1.),
                );
                soft_panel(
                    370.,
                    285.,
                    260.,
                    54.,
                    13.,
                    color(0xf8dfb6, 1.),
                    color(0xe6c18d, 0.72),
                );
                for (x, y) in [(435., 312.), (500., 304.), (565., 312.)] {
                    draw_ellipse(x, y + 10., 15., 4., 0., color(0x806348, 0.17));
                    draw_ellipse(x - 6., y + 4., 5., 3., -0.3, color(0x79b98c, 1.));
                    draw_ellipse(x + 6., y + 4., 5., 3., 0.3, color(0x79b98c, 1.));
                    draw_ellipse(x, y, 12., 8., 0., color(0x286a5b, 1.));
                    draw_ellipse(x, y - 1., 8., 5., 0., color(0x81c797, 1.));
                    draw_line(x - 4., y - 1., x + 4., y - 1., 0.8, color(0x4e9275, 0.8));
                    draw_line(x, y - 5., x, y + 4., 0.8, color(0x4e9275, 0.8));
                    draw_circle(x + 9., y - 1., 4.5, color(0x9bd39f, 1.));
                    draw_circle(x + 10., y - 3., 1.2, color(0x143f4b, 1.));
                }
                for sparkle in [(397., 300.), (604., 327.)] {
                    draw_circle(sparkle.0, sparkle.1, 2., color(0x66cfc0, 0.9));
                }
                pill(&font, 385., 350., 230., 55., "WATCH AUTO DEMO", true);
                pill(&font, 406., 417., 188., 38., "SKIP · PLAY NOW", false);
            } else {
                ui_text(
                    &font,
                    "THREE QUICK STEPS",
                    345.,
                    177.,
                    18.,
                    color(0x185562, 1.),
                );
                ui_text(
                    &font,
                    &format!("{} OF 3", game.step + 1),
                    602.,
                    177.,
                    13.,
                    color(0xc98157, 1.),
                );
                let steps = [
                    "Choose any keeper along the bottom.",
                    "Tap one glowing gift to gather supplies.",
                    "Choose PATH, then tap dry sand.",
                ];
                ui_text(
                    &font,
                    steps[game.step.min(2)],
                    345.,
                    220.,
                    16.,
                    color(0x31575b, 1.),
                );
                ui_text(
                    &font,
                    "Your match timer is paused.",
                    345.,
                    244.,
                    13.,
                    color(0x537173, 1.),
                );
                pill(&font, 406., 253., 188., 38., "SKIP TUTORIAL", false);
            }
        }
        if game.tutorial && game.running && game.step < 3 {
            let pulse = 0.48 + (get_time() as f32 * 4.).sin().abs() * 0.42;
            match game.step {
                0 => draw_rectangle_lines(157., 566., 401., 76., 3., color(0xffd271, pulse)),
                1 => {
                    if let Some(patch) = game.patches.iter().find(|patch| patch.qty > 0) {
                        draw_circle_lines(patch.x, patch.y, 22., 3., color(0xffd271, pulse));
                    }
                }
                2 => draw_rectangle_lines(710., 566., 78., 76., 3., color(0xffd271, pulse)),
                3 => draw_rectangle_lines(636., 566., 78., 76., 3., color(0xffd271, pulse)),
                _ => draw_rectangle_lines(710., 566., 78., 76., 3., color(0xffd271, pulse)),
            }
        }
        if game.demo {
            let (term, explanation) = if game.demo_clock < 2.5 {
                (
                    "GIFT",
                    "Glowing gifts hold shared supplies: glass, wood and star sand.",
                )
            } else if game.demo_clock < 5.2 {
                (
                    "DRIFTWOOD CHANNEL",
                    "A path that guides hatchlings and helps them hurry.",
                )
            } else if game.demo_clock < 8.3 {
                (
                    "SHELL WALL",
                    "A shore barrier that softens and redirects incoming surf.",
                )
            } else if game.demo_clock < 11.5 {
                (
                    "RISING TIDE",
                    "The waterline moves inland as the 8-minute sunset runs out.",
                )
            } else if game.demo_clock < 18. {
                (
                    "WAVE WARNING",
                    "The glowing lane shows where the next wave will hit.",
                )
            } else if game.rescued == 0 {
                (
                    "FOLLOW THE HATCHLINGS",
                    "A clear route to the water is what makes a rescue.",
                )
            } else {
                (
                    "SAFE RESCUE",
                    "When hatchlings reach the ocean, they are safe.",
                )
            };
            soft_panel(
                235.,
                458.,
                530.,
                70.,
                12.,
                color(0x123f49, 0.96),
                color(0xffdc9d, 0.62),
            );
            ui_text(&font, term, 256., 484., 15., color(0xffd889, 1.));
            ui_text(&font, explanation, 256., 510., 14., color(0xffefcf, 1.));
            pill(&font, 820., 535., 160., 29., "SKIP DEMO", false);
        }
        if game.demo_finished {
            draw_rectangle(0., 0., W, H, color(0x183746, 0.56));
            soft_panel(
                276.,
                128.,
                448.,
                408.,
                18.,
                color(0xfff0d3, 0.99),
                color(0xc98157, 0.88),
            );
            rounded_rect(294., 144., 5., 374., 2., color(0xd67a58, 0.85));
            ui_text(
                &font,
                if game.rescued > 0 {
                    "YOU'VE GOT THE SHORE"
                } else {
                    "YOUR TURN ON THE SHORE"
                },
                326.,
                174.,
                22.,
                color(0x185562, 1.),
            );
            ui_text(
                &font,
                if game.rescued > 0 {
                    "You saw a hatchling reach the sea. Key words:"
                } else {
                    "The demo couldn't finish a rescue. Key words:"
                },
                326.,
                202.,
                15.,
                color(0x537173, 1.),
            );
            ui_text(
                &font,
                "TIDE  ·  Water moves inland over 8 minutes.",
                326.,
                239.,
                15.,
                color(0x31575b, 1.),
            );
            ui_text(
                &font,
                "GIFTS  ·  Supplies shared by the whole team.",
                326.,
                275.,
                15.,
                color(0x31575b, 1.),
            );
            ui_text(
                &font,
                "CHANNEL  ·  A fast lane for little turtles.",
                326.,
                311.,
                15.,
                color(0x31575b, 1.),
            );
            ui_text(
                &font,
                "SHELL WALL  ·  Turns and softens a wave.",
                326.,
                347.,
                15.,
                color(0x31575b, 1.),
            );
            pill(&font, 370., 379., 260., 52., "PLAY MY FIRST MATCH", true);
            pill(&font, 400., 438., 200., 40., "WATCH AGAIN", false);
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
        if is_key_pressed(KeyCode::G) {
            game.spawn_gull()
        }
        if is_key_pressed(KeyCode::P) {
            game.ping_modes[0] = true;
            game.ability_modes[0] = false;
            game.lantern_modes[0] = false;
            game.selected[0] = None
        }
        if is_key_pressed(KeyCode::Q) {
            if game.ability_cooldowns[0] <= 0. {
                game.ability_modes[0] = true;
                game.ping_modes[0] = false;
                game.lantern_modes[0] = false;
                game.selected[0] = None;
                game.toast("Tap a shore tile to focus your keeper ability.");
            }
        }
        if is_key_pressed(KeyCode::Key1) {
            game.selected[0] = Some(Plan::Fortress)
        }
        if is_key_pressed(KeyCode::Key2) {
            game.selected[0] = Some(Plan::Wall)
        }
        if is_key_pressed(KeyCode::Key3) {
            game.selected[0] = Some(Plan::Channel)
        }
        game.update(dt);
        next_frame().await;
    }
}
fn format_time(t: f32) -> String {
    let s = t.max(0.) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}
