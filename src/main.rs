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
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Plan {
    Fortress,
    Wall,
    Channel,
}
impl Plan {
    fn cost(self) -> [u32; 3] {
        match self {
            Self::Fortress => [7, 2, 4],
            Self::Wall => [3, 5, 2],
            Self::Channel => [1, 6, 2],
        }
    }
    fn hp(self) -> f32 {
        match self {
            Self::Fortress => 100.,
            Self::Wall => 68.,
            Self::Channel => 44.,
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
}
struct Wave {
    x: f32,
    y: f32,
    prev: f32,
    v: f32,
    width: f32,
    warn: f32,
    hit: HashSet<usize>,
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
    guardian: usize,
    selected: Option<Plan>,
    lantern_mode: bool,
    ping_mode: bool,
    builds: Vec<Build>,
    lanterns: Vec<(f32, f32, f32)>,
    turtles: Vec<Turtle>,
    waves: Vec<Wave>,
    gulls: Vec<Gull>,
    patches: Vec<Patch>,
    pings: Vec<Ping>,
    brood: f32,
    wave_clock: f32,
    gull_clock: f32,
    wind_clock: f32,
    rescued: u32,
    toast: String,
    toast_time: f32,
    tutorial: bool,
    step: usize,
    speed: f32,
    paused: bool,
    cursors: Vec<Option<(f32, f32)>>,
}
impl Game {
    fn new(seed: u32) -> Self {
        let mut g = Self {
            time: 0.,
            running: false,
            over: false,
            won: false,
            seed,
            inv: [18, 16, 12],
            players: 1,
            guardian: 0,
            selected: None,
            lantern_mode: false,
            ping_mode: false,
            builds: vec![],
            lanterns: vec![],
            turtles: vec![],
            waves: vec![],
            gulls: vec![],
            patches: vec![],
            pings: vec![],
            brood: 0.,
            wave_clock: 0.,
            gull_clock: 0.,
            wind_clock: 0.,
            rescued: 0,
            toast: String::new(),
            toast_time: 0.,
            tutorial: true,
            step: 0,
            speed: 1.,
            paused: false,
            cursors: vec![None; 4],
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
        [28., 17., 10.][self.phase()]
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
        });
    }
    fn spawn_wave(&mut self) {
        let x = 150. + self.rand() * 700.;
        let y = self.shore() + 24.;
        let v = self.wave_speed() * (0.8 + self.rand() * 0.4);
        let width = [300., 390., 480.][self.phase()];
        self.waves.push(Wave {
            x,
            y,
            prev: y,
            v,
            width,
            warn: 4.5,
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
    fn lesson(&mut self, a: u32) {
        if !self.tutorial {
            return;
        }
        let expect = [0, 1, 2, 3, 4, 5][self.step.min(5)];
        if a == expect {
            self.step += 1;
            if self.step >= 6 {
                self.tutorial = false;
                self.toast("Lesson complete! The shore is yours.")
            } else {
                self.toast("Nice! Keep going with the shore lesson.")
            }
        }
    }
    fn click(&mut self, x: f32, y: f32, player: usize) {
        if self.tutorial && !self.running {
            if hit(x, y, 390., 350., 220., 55.) {
                self.running = true;
                self.step = 0;
                self.toast("Choose a guardian, then gather and build together.")
            } else if hit(x, y, 416., 417., 170., 38.) {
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
            self.ping_mode = true;
            self.selected = None;
            self.lantern_mode = false;
            return;
        }
        if y > 580. && x < 156. {
            self.players = (self.players % 4) + 1;
            self.toast(&format!("{} keepers on the shared shore", self.players));
            return;
        }
        if y > 580. {
            if hit(x, y, 160., 585., 130., 54.) {
                self.guardian = 0;
                self.lesson(0);
                return;
            }
            if hit(x, y, 294., 585., 130., 54.) {
                self.guardian = 1;
                self.lesson(0);
                return;
            }
            if hit(x, y, 428., 585., 130., 54.) {
                self.guardian = 2;
                self.lesson(0);
                return;
            }
            if hit(x, y, 565., 585., 124., 54.) {
                self.selected = Some(Plan::Fortress);
                self.lantern_mode = false;
                self.ping_mode = false;
                return;
            }
            if hit(x, y, 693., 585., 112., 54.) {
                self.selected = Some(Plan::Wall);
                self.lantern_mode = false;
                self.ping_mode = false;
                return;
            }
            if hit(x, y, 809., 585., 118., 54.) {
                self.selected = Some(Plan::Channel);
                self.lantern_mode = false;
                self.ping_mode = false;
                return;
            }
            if hit(x, y, 932., 585., 58., 54.) {
                self.lantern_mode = true;
                self.selected = None;
                return;
            }
        }
        if self.ping_mode {
            self.pings.push(Ping {
                x,
                y,
                age: 0.,
                player,
            });
            self.ping_mode = false;
            self.toast("Blueprint ping shared with the team.");
            self.lesson(5);
            return;
        }
        if self.lantern_mode {
            if self.inv[2] >= 4 {
                self.inv[2] -= 4;
                let r = if self.guardian == 2 { 106. } else { 82. };
                self.lanterns.push((x, y, r));
                self.lesson(4);
                self.toast("Bubble lantern placed — a safe little glow.")
            } else {
                self.toast("Gather 4 starlight sand first.")
            }
            self.lantern_mode = false;
            return;
        }
        if let Some(i) = self
            .patches
            .iter()
            .position(|p| p.qty > 0 && (p.x - x).hypot(p.y - y) < 27.)
        {
            let take = self.patches[i]
                .qty
                .min(if self.guardian == 2 { 3 } else { 2 });
            self.patches[i].qty -= take;
            self.inv[self.patches[i].kind] += take;
            self.lesson(1);
            self.toast("Supplies added to the shared pool!");
            return;
        }
        if let Some(plan) = self.selected {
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
            let bonus = if self.guardian == 0 && matches!(plan, Plan::Fortress | Plan::Wall) {
                2.
            } else {
                1.
            };
            let duration = match plan {
                Plan::Fortress => 4.,
                Plan::Wall => 3.,
                Plan::Channel => 3.5,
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
            self.selected = None;
            self.lesson(match plan {
                Plan::Channel => 2,
                Plan::Wall => 3,
                _ => 99,
            });
            self.toast("Blueprint set — it will form over a moment.");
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
        if self.over || !self.running || self.paused || self.tutorial {
            return;
        }
        let d = dt * self.speed;
        let old = self.time;
        self.time = (self.time + d).min(480.);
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
            self.toast("A dune gust is shifting loose sand.");
            for b in &mut self.builds {
                if b.plan == Plan::Channel && (b.x - x).hypot(b.y - y) < 100. {
                    b.hp = (b.hp - 8.).max(0.)
                }
            }
        }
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
                let anchor = anchors
                    .iter()
                    .any(|(x, y)| (*x - b.x).hypot(*y - b.y) < 58.);
                let mut mult = if shield {
                    0.45
                } else if anchor {
                    0.65
                } else {
                    1.
                };
                if b.plan == Plan::Wall {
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
                        t.y = (t.y - 18.).max(218.)
                    }
                }
            }
            if w.y < 200. {
                remove.push(wi)
            }
        }
        for i in remove.into_iter().rev() {
            self.waves.remove(i);
        }
        self.builds.retain(|b| b.hp > 0.);
        for g in &mut self.gulls {
            g.x += g.dir * 31. * d;
            g.wob += d;
            if self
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
        for t in &mut self.turtles {
            if !t.active {
                continue;
            }
            if t.stun > 0. {
                t.stun = (t.stun - d).max(0.);
                continue;
            }
            t.wiggle += d * 4.;
            let guide = self
                .lanterns
                .iter()
                .any(|(x, y, r)| (t.x - x).hypot(t.y - y) < *r);
            let boost = self
                .builds
                .iter()
                .any(|b| b.plan == Plan::Channel && (b.x - t.x).hypot(b.y - t.y) < 36.);
            let tx = 500. + (t.wiggle.sin() * 48.);
            let ty = 605.;
            let dx = tx - t.x;
            let dy = ty - t.y;
            let l = (dx * dx + dy * dy).sqrt().max(1.);
            let sp = t.speed * if boost { 1.65 } else { 1. } * if guide { 1.18 } else { 1. };
            t.x += dx / l * sp * d;
            t.y += dy / l * sp * d;
            if t.y >= safe_shore - 4. {
                t.active = false;
                self.rescued += 1;
                if self.rescued >= GOAL {
                    self.over = true;
                    self.won = true;
                    self.running = false
                }
            }
        }
        if self.time >= 480. {
            self.over = true;
            self.running = false;
            self.won = self.rescued >= GOAL
        }
        let _ = old;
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
fn pill(x: f32, y: f32, w: f32, h: f32, s: &str, active: bool) {
    draw_rectangle(
        x,
        y,
        w,
        h,
        if active {
            color(0xd46c52, 0.97)
        } else {
            color(0x164e59, 0.9)
        },
    );
    draw_rectangle_lines(x, y, w, h, 1.5, color(0xffe4a7, 0.9));
    draw_text(s, x + 10., y + h * 0.66, 15., color(0xfff3d5, 1.));
}

#[macroquad::main(conf)]
async fn main() {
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
        let bg = match light_phase {
            0 => color(0xffd17b, 1.),
            1 => color(0xf5a978, 1.),
            2 => color(0xe98d8d, 1.),
            _ => color(0x657394, 1.),
        };
        clear_background(bg);
        // Golden hour sky, rolling dunes, and ocean bands.
        draw_circle(810., 104., 42., color(0xfff0a3, 0.95));
        draw_circle(810., 104., 64., color(0xffdc79, 0.12));
        for i in 0..5 {
            draw_ellipse(
                120. + i as f32 * 220.,
                198. + (i % 2) as f32 * 13.,
                190.,
                38.,
                0.,
                color([0xffedb5, 0xffc293, 0xffdca0][i % 3], 0.48),
            );
        }
        draw_rectangle(0., 220., W, 430., color(0xeebd79, 1.));
        draw_ellipse(500., 269., 640., 92., 0., color(0xf6d094, 1.));
        let shore = game.shore();
        draw_rectangle(0., shore, W, 75., color(0x0f6370, 1.));
        draw_rectangle(0., shore + 15., W, 60., color(0x0d7780, 0.75));
        for j in 0..5 {
            draw_line(
                (j as f32 * 211. + game.time * 12.) % 1100. - 50.,
                shore + 15. + j as f32 * 13.,
                (j as f32 * 211. + game.time * 12.) % 1100. + 140.,
                shore + 15. + j as f32 * 13.,
                2.,
                color(0x8ee8d0, 0.35),
            );
        }
        draw_rectangle(0., shore, W, 12., color(0xa9fff0, 0.5));
        draw_line(0., shore, W, shore, 3., color(0xe5fff1, 0.86));
        draw_text("NEST", 455., 236., 15., color(0x8c533b, 0.8));
        // Buildable tile hints taper naturally with the tide.
        for c in 0..20 {
            for r in 0..8 {
                let x = c as f32 * GRID;
                let y = 250. + r as f32 * GRID;
                if y + GRID < shore {
                    draw_rectangle_lines(x, y, GRID, GRID, 0.55, color(0xfff0c0, 0.14));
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
                draw_circle(p.x, p.y, 13., color(0x543c33, 0.2));
                draw_circle(p.x, p.y - 2., 11., cc);
                draw_circle(p.x - 3., p.y - 5., 3., color(0xffffff, 0.9));
                draw_text(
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
                    if game.guardian == 2 {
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
        for w in &game.waves {
            if w.warn > 0. {
                draw_rectangle(
                    w.x - w.width / 2.,
                    shore - 24.,
                    w.width,
                    shore - 4.,
                    color(0x51dacc, 0.14),
                );
                draw_text(
                    "SURF INCOMING",
                    w.x - 52.,
                    shore - 34.,
                    14.,
                    color(0xefffff, 1.),
                );
            } else {
                draw_ellipse(
                    w.x,
                    w.y,
                    w.width * 0.54,
                    19.,
                    0.,
                    color(0x64e1d1, warn_alpha(w)),
                );
                draw_ellipse(
                    w.x,
                    w.y - 5.,
                    w.width * 0.51,
                    10.,
                    0.,
                    color(0xdafff5, 0.72),
                );
            }
        }
        for g in &game.gulls {
            let bob = (g.wob * 5.).sin() * 4.;
            draw_circle(g.x, g.y + bob, 7., color(0xfff4d7, 1.));
            draw_line(
                g.x - 12.,
                g.y + bob - 3.,
                g.x,
                g.y + bob - 9.,
                2.,
                color(0x695954, 1.),
            );
            draw_line(
                g.x,
                g.y + bob - 9.,
                g.x + 11.,
                g.y + bob - 2.,
                2.,
                color(0x695954, 1.),
            );
        }
        for t in &game.turtles {
            if !t.active {
                continue;
            }
            let bob = (t.wiggle * 2.).sin() * 2.;
            draw_ellipse(t.x, t.y + bob, 12., 9., 0., color(0x397c66, 1.));
            draw_circle(t.x, t.y + bob - 2., 8., color(0x72b88e, 1.));
            draw_circle(t.x - 2., t.y + bob - 2., 3., color(0x418364, 1.));
            draw_circle(t.x + 5., t.y + bob - 4., 1.5, color(0x143f4b, 1.));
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
        // HUD
        draw_rectangle(0., 0., W, 72., color(0x103f4a, 0.88));
        draw_text("TIDEKEEPERS", 18., 29., 21., color(0xffe6b0, 1.));
        let phase = ["LOW EBB", "SWELLING SURF", "GOLDEN SURGE"][game.phase()];
        draw_text(phase, 18., 53., 14., color(0x9be7d7, 1.));
        let light_name = ["DAYLIGHT", "GOLDEN HOUR", "SUNSET", "BLUE HOUR"][light_phase];
        draw_text(light_name, 18., 68., 11., color(0xffe6b0, 0.95));
        draw_text(
            &format!(
                "{}  ·  HIGH TIDE IN {}",
                format_time(game.time),
                format_time(480. - game.time)
            ),
            326.,
            28.,
            17.,
            color(0xfff0ce, 1.),
        );
        draw_text(
            &format!(
                "GLASS {}   WOOD {}   STAR SAND {}",
                game.inv[0], game.inv[1], game.inv[2]
            ),
            326.,
            52.,
            14.,
            color(0xc8f2e6, 1.),
        );
        draw_text(
            &format!("RESCUED {:02}/{}", game.rescued, GOAL),
            790.,
            54.,
            15.,
            color(0xffe6a0, 1.),
        );
        pill(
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
        pill(199., 82., 92., 39., "+60 SEC", false);
        pill(296., 82., 74., 39., "WAVE", false);
        pill(375., 82., 80., 39., "GULL", false);
        pill(460., 82., 82., 39., "PING", false);
        pill(
            865.,
            82.,
            122.,
            39.,
            if game.paused { "RESUME" } else { "PAUSE" },
            false,
        );
        draw_rectangle(0., 574., W, 76., color(0x103f4a, 0.94));
        pill(
            10.,
            585.,
            142.,
            52.,
            &format!("KEEPERS {} / 4", game.players),
            false,
        );
        pill(160., 585., 128., 52., "CORALIE", game.guardian == 0);
        pill(294., 585., 128., 52., "FINN", game.guardian == 1);
        pill(428., 585., 128., 52., "MIRA", game.guardian == 2);
        pill(
            565.,
            585.,
            124.,
            52.,
            "ANCHOR",
            game.selected == Some(Plan::Fortress),
        );
        pill(
            693.,
            585.,
            112.,
            52.,
            "SHELL",
            game.selected == Some(Plan::Wall),
        );
        pill(
            809.,
            585.,
            118.,
            52.,
            "CHANNEL",
            game.selected == Some(Plan::Channel),
        );
        pill(932., 585., 58., 52., "GLOW", game.lantern_mode);
        if game.toast_time > 0. {
            draw_rectangle(300., 528., 400., 34., color(0x103f4a, 0.88));
            draw_text(&game.toast, 315., 551., 15., color(0xffefcf, 1.));
        }
        if game.tutorial && (!game.running || game.step < 6) {
            draw_rectangle(0., 0., W, H, color(0x0a2c34, 0.49));
            draw_rectangle(276., 148., 448., 360., color(0xffedc8, 0.98));
            draw_rectangle_lines(276., 148., 448., 360., 3., color(0xc98157, 1.));
            if !game.running {
                draw_text(
                    "A LITTLE SHORE SCHOOL",
                    324.,
                    194.,
                    22.,
                    color(0x185562, 1.),
                );
                draw_text(
                    "Guide tiny turtles home before high tide.",
                    326.,
                    232.,
                    17.,
                    color(0x31575b, 1.),
                );
                draw_text(
                    "Gather · build · guide · care for the shore.",
                    314.,
                    261.,
                    16.,
                    color(0x31575b, 1.),
                );
                pill(385., 350., 230., 55., "START THE LESSON", true);
                pill(416., 417., 170., 38., "JUMP IN", false);
            } else {
                draw_text("SHORE SCHOOL", 332., 191., 21., color(0x185562, 1.));
                let steps = [
                    "1 · Pick a keeper at the bottom.",
                    "2 · Tap a glowing resource to gather.",
                    "3 · Select CHANNEL, then tap sand.",
                    "4 · Place a SHELL wall near the shore.",
                    "5 · Tap GLOW, then place a lantern.",
                    "6 · Tap PING (P) then mark a tile.",
                ];
                draw_text(
                    steps[game.step.min(5)],
                    325.,
                    256.,
                    17.,
                    color(0x31575b, 1.),
                );
                draw_text(
                    "Your match clock waits while you learn.",
                    329.,
                    294.,
                    14.,
                    color(0x537173, 1.),
                );
                draw_text(
                    "Try the highlighted shore action to continue.",
                    322.,
                    390.,
                    15.,
                    color(0x31575b, 1.),
                );
            }
        }
        if game.over {
            draw_rectangle(0., 0., W, H, color(0x0b3139, 0.76));
            draw_rectangle(300., 205., 400., 250., color(0xffedc8, 0.98));
            draw_text(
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
            draw_text(
                &format!("{} hatchlings reached the ocean", game.rescued),
                354.,
                306.,
                16.,
                color(0x31575b, 1.),
            );
            pill(390., 366., 220., 54., "NEW SHORE", true);
        }
        // Mouse and touch input are mapped to the same shared shore; touch index gives distinct keeper cursors.
        if is_mouse_button_pressed(MouseButton::Left) {
            let p = mouse_position();
            game.click(p.0 * sx, p.1 * sy, 0)
        }
        let touches = touches();
        for (i, t) in touches.iter().enumerate() {
            let player = i.min(3);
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
            game.ping_mode = true;
            game.selected = None
        }
        if is_key_pressed(KeyCode::Key1) {
            game.selected = Some(Plan::Fortress)
        }
        if is_key_pressed(KeyCode::Key2) {
            game.selected = Some(Plan::Wall)
        }
        if is_key_pressed(KeyCode::Key3) {
            game.selected = Some(Plan::Channel)
        }
        game.update(dt);
        next_frame().await;
    }
}
fn warn_alpha(w: &Wave) -> f32 {
    (0.55 + (w.y / 1000.).sin().abs() * 0.3).min(0.85)
}
fn format_time(t: f32) -> String {
    let s = t.max(0.) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}
