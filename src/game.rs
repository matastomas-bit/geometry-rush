//! Gameplay simulation and run control.
use crate::audio::{MusicKind, Sfx};
use crate::consts::*;
use crate::levels::LevelDef;
use crate::particles::Particles;
use crate::save::Record;
use crate::world::{build_world, GameObject, World};
use crate::{App, State, Toast};
use macroquad::prelude::*;
use std::collections::HashSet;

/* ===================== TYPES ===================== */

#[derive(Clone, Copy)]
pub struct TrailPoint {
    pub x: f32,
    pub y: f32,
    pub rot: f32,
    pub life: f32,
}

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub rot: f32,
    pub grounded: bool,
    pub was_grounded: bool,
    pub r: f32,
    pub mode: Mode,
    pub gravity_dir: f32,
    pub air_time: f32,
    pub jump_hold: bool,
    pub dash: f32,
    pub trail: Vec<TrailPoint>,
    pub prev_x: f32,
}

impl Player {
    pub fn spawn(x: f32, y: f32, speed_index: usize) -> Self {
        Self {
            x,
            y,
            vy: 0.0,
            rot: 0.0,
            grounded: false,
            was_grounded: false,
            r: Mode::Cube.radius(),
            mode: Mode::Cube,
            gravity_dir: 1.0,
            air_time: 0.0,
            jump_hold: false,
            dash: 0.0,
            trail: Vec::new(),
            prev_x: x,
        }
        .with_speed(speed_index)
    }

    fn with_speed(mut self, _speed_index: usize) -> Self {
        self.r = self.mode.radius();
        self
    }
}

#[derive(Clone, Copy)]
pub struct Checkpoint {
    pub x: f32,
    pub y: f32,
    pub mode: Mode,
    pub gravity_dir: f32,
    pub speed: usize,
    pub rot: f32,
}

#[derive(Clone, Copy, Default)]
pub struct InputState {
    pub held: bool,
    pub press_buffer: f32,
}

#[derive(Default)]
pub struct Events {
    pub sfx: Vec<Sfx>,
    pub toast: Option<String>,
    pub flash: Option<(Color, f32)>,
    pub died: bool,
    pub completed: bool,
}

/* ===================== COLLISION HELPERS ===================== */

fn circle_rect(cx: f32, cy: f32, r: f32, rx: f32, ry: f32, rw: f32, rh: f32) -> bool {
    let nx = cx.clamp(rx, rx + rw);
    let ny = cy.clamp(ry, ry + rh);
    let dx = cx - nx;
    let dy = cy - ny;
    dx * dx + dy * dy <= r * r
}

fn point_in_tri(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32) -> bool {
    let d1 = (px - bx) * (ay - by) - (ax - bx) * (py - by);
    let d2 = (px - cx) * (by - cy) - (bx - cx) * (py - cy);
    let d3 = (px - ax) * (cy - ay) - (cx - ax) * (py - ay);
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

fn dist_seg_sq(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let dx = bx - ax;
    let dy = by - ay;
    let len2 = if dx * dx + dy * dy == 0.0 {
        1.0
    } else {
        dx * dx + dy * dy
    };
    let mut t = ((px - ax) * dx + (py - ay) * dy) / len2;
    t = t.clamp(0.0, 1.0);
    let qx = ax + dx * t;
    let qy = ay + dy * t;
    let ex = px - qx;
    let ey = py - qy;
    ex * ex + ey * ey
}

fn circle_tri(
    cx: f32,
    cy: f32,
    r: f32,
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    ex: f32,
    ey: f32,
) -> bool {
    if point_in_tri(cx, cy, ax, ay, bx, by, ex, ey) {
        return true;
    }
    let r2 = r * r;
    dist_seg_sq(cx, cy, ax, ay, bx, by) <= r2
        || dist_seg_sq(cx, cy, bx, by, ex, ey) <= r2
        || dist_seg_sq(cx, cy, ex, ey, ax, ay) <= r2
}

/* ===================== PHYSICS ===================== */

fn land(p: &mut Player) {
    p.grounded = true;
    p.vy = 0.0;
    p.air_time = 0.0;
    if p.mode == Mode::Cube || p.mode == Mode::Robot {
        p.rot = (p.rot / (std::f32::consts::FRAC_PI_2)).round() * std::f32::consts::FRAC_PI_2;
    }
}

fn wall_collision(p: &Player, w: &World) -> bool {
    let r = p.r * 0.82;
    for s in &w.solids {
        if !circle_rect(p.x, p.y, r, s.x, s.y, s.w, s.h) {
            continue;
        }
        if p.y + p.r <= s.y + 8.0 {
            continue;
        }
        if p.y - p.r >= s.y + s.h - 8.0 {
            continue;
        }
        return true;
    }
    false
}

fn solid_collision(p: &mut Player, w: &World) -> bool {
    let r = p.r * 0.88;
    for s in &w.solids {
        if !circle_rect(p.x, p.y, r, s.x, s.y, s.w, s.h) {
            continue;
        }
        if p.mode == Mode::Wave {
            return true;
        }
        if p.vy >= 0.0 && p.y < s.y + 4.0 {
            p.y = s.y - p.r;
            land(p);
        } else if p.vy <= 0.0 && p.y > s.y + s.h - 4.0 {
            p.y = s.y + s.h + p.r;
            p.vy = 0.0;
            if p.gravity_dir < 0.0 {
                land(p);
            }
        } else {
            return true;
        }
    }
    false
}

fn plane_collision(p: &mut Player, w: &World, dt: f32) {
    if w.floor_at(p.x) {
        if p.y + p.r > GROUND_Y && p.y < GROUND_Y + p.r - 2.0 {
            let was_above = p.y + p.r - p.vy * dt <= GROUND_Y + 6.0;
            p.y = GROUND_Y - p.r;
            if p.gravity_dir > 0.0 {
                if was_above {
                    land(p);
                }
            } else if p.vy > 0.0 {
                p.vy = 0.0;
            }
        }
    }
    if p.y - p.r < CEIL_Y {
        p.y = CEIL_Y + p.r;
        if p.vy < 0.0 {
            p.vy = 0.0;
        }
        if p.gravity_dir < 0.0 {
            land(p);
        }
    }
}

fn hazard_collision(p: &Player, w: &World) -> bool {
    for h in &w.hazards {
        if h.kind == ObjType::Spike || h.kind == ObjType::SpikeDown {
            let half = TILE * 0.5;
            let hit_r = p.r * 0.62;
            if circle_tri(p.x, p.y, hit_r, h.cx - half, h.by, h.cx, h.top_y, h.cx + half, h.by) {
                return true;
            }
        } else if h.kind == ObjType::Saw {
            let dx = p.x - h.cx;
            let dy = p.y - h.cy;
            let rr = h.r * 0.68 + p.r * 0.5;
            if dx * dx + dy * dy < rr * rr {
                return true;
            }
        }
    }
    false
}

fn try_orb(
    p: &mut Player,
    w: &mut World,
    time: f64,
    particles: &mut Particles,
    sfx: &mut Vec<Sfx>,
) -> bool {
    for o in &mut w.orbs {
        if o.cool_until > time {
            continue;
        }
        let dx = p.x - o.cx;
        let dy = p.y - o.cy;
        let rr = 50.0 + p.r;
        if dx * dx + dy * dy > rr * rr {
            continue;
        }
        o.cool_until = time + 0.35;
        if o.kind == ObjType::OrbY {
            p.vy = -720.0 * p.gravity_dir;
        } else if o.kind == ObjType::OrbP {
            p.vy = -520.0 * p.gravity_dir;
        } else {
            p.gravity_dir *= -1.0;
            p.vy = 0.0;
        }
        p.grounded = false;
        sfx.push(Sfx::Orb);
        particles.burst_opts(
            o.cx,
            o.cy,
            14,
            &[rgb(0xffe45e), WHITE],
            280.0,
            5.0,
            0.5,
            0.0,
            0,
            None,
            1.0,
        );
        return true;
    }
    false
}

fn apply_mode(p: &mut Player, particles: &mut Particles, mode: Mode) {
    if p.mode == mode {
        return;
    }
    p.mode = mode;
    p.r = mode.radius();
    p.rot = 0.0;
    p.jump_hold = false;
    if mode == Mode::Wave {
        p.vy = 0.0;
    }
    if mode == Mode::Ship {
        p.vy = p.vy.clamp(-240.0, 240.0);
    }
    particles.burst(
        p.x,
        p.y,
        16,
        mode.color(),
        220.0,
        5.0,
        0.6,
        0.0,
    );
}

/// Advance the player by one fixed step. Returns `true` when the player died.
pub fn update_player(
    p: &mut Player,
    w: &mut World,
    input: &mut InputState,
    particles: &mut Particles,
    time: f64,
    speed_index: usize,
    dt: f32,
    sfx: &mut Vec<Sfx>,
) -> bool {
    p.r = p.mode.radius();
    let gdir = p.gravity_dir;
    let speed =
        SPEEDS[speed_index.min(4)] * TILE * if p.dash > 0.0 { 1.55 } else { 1.0 };
    let hold = input.held;
    p.was_grounded = p.grounded;

    if input.press_buffer > 0.0 && !p.grounded && try_orb(p, w, time, particles, sfx) {
        input.press_buffer = 0.0;
    }

    match p.mode {
        Mode::Cube => {
            if p.grounded && input.press_buffer > 0.0 {
                input.press_buffer = 0.0;
                p.vy = -690.0 * gdir;
                p.grounded = false;
                p.jump_hold = false;
                sfx.push(Sfx::Jump);
                particles.burst_cone(
                    p.x,
                    p.y + p.r * 0.8,
                    8,
                    Mode::Cube.color(),
                    150.0,
                    4.0,
                    0.35,
                    600.0,
                    std::f32::consts::FRAC_PI_2,
                    0.9,
                );
            }
            p.vy += 2100.0 * gdir * dt;
        }
        Mode::Robot => {
            if p.grounded && input.press_buffer > 0.0 {
                input.press_buffer = 0.0;
                p.vy = -800.0 * gdir;
                p.grounded = false;
                p.jump_hold = true;
                sfx.push(Sfx::Jump);
                particles.burst_cone(
                    p.x,
                    p.y + p.r * 0.8,
                    10,
                    Mode::Robot.color(),
                    170.0,
                    5.0,
                    0.4,
                    600.0,
                    std::f32::consts::FRAC_PI_2,
                    std::f32::consts::PI,
                );
            }
            if hold && p.jump_hold && p.vy * gdir < 0.0 {
                p.vy -= 1550.0 * gdir * dt;
            }
            if !hold {
                p.jump_hold = false;
            }
            p.vy += 2550.0 * gdir * dt;
        }
        Mode::Ball => {
            if p.grounded && input.press_buffer > 0.0 {
                input.press_buffer = 0.0;
                p.gravity_dir *= -1.0;
                p.grounded = false;
                p.vy = 0.0;
                sfx.push(Sfx::Orb);
                particles.burst(p.x, p.y, 14, Mode::Ball.color(), 180.0, 5.0, 0.5, 0.0);
            }
            p.vy += 2400.0 * p.gravity_dir * dt;
        }
        Mode::Spider => {
            if p.grounded && input.press_buffer > 0.0 {
                input.press_buffer = 0.0;
                p.gravity_dir *= -1.0;
                p.grounded = false;
                p.vy = 0.0;
                sfx.push(Sfx::Orb);
                particles.burst(p.x, p.y, 12, Mode::Spider.color(), 170.0, 5.0, 0.45, 0.0);
            }
            p.vy += 2500.0 * p.gravity_dir * dt;
        }
        Mode::Ufo => {
            if input.press_buffer > 0.0 {
                input.press_buffer = 0.0;
                p.vy = -600.0 * p.gravity_dir;
                sfx.push(Sfx::Jump);
                particles.burst(
                    p.x,
                    p.y + p.r,
                    8,
                    Mode::Ufo.color(),
                    140.0,
                    4.0,
                    0.4,
                    300.0,
                );
            }
            p.vy += 1300.0 * p.gravity_dir * dt;
        }
        Mode::Ship => {
            p.vy += 1150.0 * p.gravity_dir * dt;
            if hold {
                p.vy -= 2450.0 * p.gravity_dir * dt;
            }
            p.vy = p.vy.clamp(-380.0, 380.0);
        }
        Mode::Wave => {
            p.vy = if hold { -345.0 } else { 345.0 } * p.gravity_dir;
        }
    }
    p.vy = p.vy.clamp(-1300.0, 1200.0);

    // Rotation and trail.
    match p.mode {
        Mode::Cube | Mode::Robot => {
            if !p.grounded {
                p.rot += speed.signum() * dt * 4.4;
            } else {
                let target = (p.rot / (std::f32::consts::FRAC_PI_2)).round()
                    * std::f32::consts::FRAC_PI_2;
                p.rot = lerp(p.rot, target, (dt * 18.0).min(1.0));
            }
        }
        Mode::Ball => {
            p.rot += dt * speed / p.r.max(10.0) * 0.7;
        }
        Mode::Ship => {
            p.rot = lerp(
                p.rot,
                (p.vy / 380.0).clamp(-1.0, 1.0) * 0.55,
                (dt * 10.0).min(1.0),
            );
        }
        Mode::Wave => {
            // Point the arrow along the actual flight direction.
            p.rot = p.vy.atan2(speed.max(1.0));
        }
        _ => {
            p.rot = lerp(p.rot, 0.0, (dt * 8.0).min(1.0));
        }
    }
    if p.dash > 0.0 {
        p.dash -= dt;
    }
    if matches!(p.mode, Mode::Ship | Mode::Ufo | Mode::Wave) || p.dash > 0.0 {
        p.trail.push(TrailPoint {
            x: p.x,
            y: p.y,
            rot: p.rot,
            life: 1.0,
        });
        let max_trail = if p.mode == Mode::Wave { 40 } else { 16 };
        if p.trail.len() > max_trail {
            p.trail.remove(0);
        }
    }
    for t in &mut p.trail {
        t.life -= dt * 3.2;
    }
    p.trail.retain(|t| t.life > 0.0);

    p.grounded = false;

    // Horizontal movement.
    p.x += speed * dt;
    if wall_collision(p, w) {
        return true;
    }

    // Vertical movement.
    p.y += p.vy * dt;
    p.air_time += dt;

    if solid_collision(p, w) {
        return true;
    }
    plane_collision(p, w, dt);

    if p.grounded && !p.was_grounded && p.mode != Mode::Wave {
        let y = if p.gravity_dir > 0.0 { p.y + p.r } else { p.y - p.r };
        let angle = if p.gravity_dir > 0.0 {
            -std::f32::consts::FRAC_PI_2
        } else {
            std::f32::consts::FRAC_PI_2
        };
        particles.burst_cone(
            p.x,
            y,
            4,
            p.mode.color(),
            110.0,
            3.5,
            0.3,
            400.0,
            angle,
            0.7,
        );
        particles.burst_cone(p.x, y, 3, WHITE, 100.0, 3.0, 0.25, 400.0, angle, 0.7);
    }

    if hazard_collision(p, w) {
        return true;
    }
    if p.y > VH + 160.0 || p.y < -180.0 {
        return true;
    }

    p.prev_x = p.x;
    false
}

fn handle_triggers(
    p: &mut Player,
    w: &World,
    prev_x: f32,
    speed_index: &mut usize,
    particles: &mut Particles,
    ev: &mut Events,
    _time: f64,
) {
    for o in &w.portals {
        if !(prev_x < o.cx && p.x >= o.cx) {
            continue;
        }
        if let Some(mode) = o.kind.portal_mode() {
            apply_mode(p, particles, mode);
            ev.sfx.push(Sfx::Portal);
            ev.flash = Some((o.kind.portal_color(), 0.22));
            ev.toast = Some(match mode {
                Mode::Wave => "WAVE - HOLD = UP / RELEASE = DOWN".into(),
                Mode::Ship => "SHIP - HOLD = FLY UP".into(),
                Mode::Ufo => "UFO - TAP = FLAP".into(),
                Mode::Ball => "BALL - TAP = FLIP GRAVITY".into(),
                Mode::Spider => "SPIDER - TAP = TELEPORT".into(),
                Mode::Robot => "ROBOT - HOLD = HIGHER JUMP".into(),
                Mode::Cube => "CUBE MODE".into(),
            });
            particles.burst(
                o.cx,
                p.y,
                18,
                o.kind.portal_color(),
                300.0,
                6.0,
                0.6,
                0.0,
            );
        } else if o.kind.is_gravity_portal() {
            p.gravity_dir = if o.kind == ObjType::PortalGrav { -1.0 } else { 1.0 };
            p.vy = 0.0;
            p.grounded = false;
            ev.sfx.push(Sfx::Portal);
            ev.flash = Some((o.kind.portal_color(), 0.25));
            ev.toast = Some(if o.kind == ObjType::PortalGrav {
                "GRAVITY UP".into()
            } else {
                "GRAVITY DOWN".into()
            });
        } else if let Some(idx) = o.kind.speed_index() {
            *speed_index = idx.min(4);
            ev.sfx.push(Sfx::Portal);
            ev.toast = Some(format!("SPEED {}", SPEED_NAMES[*speed_index]));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_pickups(
    p: &mut Player,
    w: &mut World,
    coins: &mut HashSet<i32>,
    practice: bool,
    checkpoint: &mut Option<Checkpoint>,
    particles: &mut Particles,
    ev: &mut Events,
    time: f64,
    speed_index: usize,
) {
    for c in &w.coins {
        if coins.contains(&c.id) {
            continue;
        }
        if (p.x - c.cx).abs() > 46.0 {
            continue;
        }
        let dx = p.x - c.cx;
        let dy = p.y - c.cy;
        let rr = 32.0 + p.r;
        if dx * dx + dy * dy < rr * rr {
            coins.insert(c.id);
            ev.sfx.push(Sfx::Coin);
            particles.burst_opts(
                c.cx,
                c.cy,
                14,
                &[rgb(0xffe45e), WHITE, rgb(0xffb42e)],
                220.0,
                5.0,
                0.6,
                100.0,
                1,
                None,
                1.0,
            );
        }
    }

    for pad in &mut w.pads {
        if pad.cool_until > time {
            continue;
        }
        let dx = (p.x - pad.cx).abs();
        let dy = ((p.y + p.r * p.gravity_dir) - pad.by).abs();
        if dx < 46.0 && dy < 42.0 {
            pad.cool_until = time + 0.4;
            p.vy = if pad.kind == ObjType::PadP {
                -1000.0
            } else {
                -860.0
            } * p.gravity_dir;
            p.grounded = false;
            p.jump_hold = false;
            ev.sfx.push(Sfx::Pad);
            let col = if pad.kind == ObjType::PadP {
                rgb(0xff3fa4)
            } else {
                rgb(0xffe45e)
            };
            particles.burst(pad.cx, pad.by, 12, col, 240.0, 5.0, 0.5, 300.0);
        }
    }

    if practice {
        for c in &mut w.checks {
            if c.done {
                continue;
            }
            if p.x >= c.cx {
                c.done = true;
                *checkpoint = Some(Checkpoint {
                    x: c.cx + 26.0,
                    y: p.y,
                    mode: p.mode,
                    gravity_dir: p.gravity_dir,
                    speed: speed_index,
                    rot: p.rot,
                });
                ev.sfx.push(Sfx::Check);
                particles.burst(c.cx, p.y, 16, rgb(0x38e8ff), 180.0, 5.0, 0.8, 0.0);
                ev.toast = Some("CHECKPOINT ACTIVE".into());
            }
        }
    }
}

/* ===================== APP / RUN CONTROL ===================== */

impl App {
    pub fn start_level(&mut self, index: usize, practice: bool) {
        let Some(def) = self.levels.get(index).cloned() else {
            return;
        };
        self.level_index = index as i32;
        self.save.last_level = index;
        self.save.persist();
        self.start_def(def, practice);
    }

    pub fn start_custom(&mut self, def: LevelDef, practice: bool) {
        self.level_index = -1;
        self.start_def(def, practice);
    }

    fn start_def(&mut self, def: LevelDef, practice: bool) {
        let speed = def.speed.min(4);
        let world = build_world(&def);
        let theme_index = world.theme_index;
        self.world = Some(world);
        self.state = State::Playing;
        self.practice = practice;
        self.attempts = 1;
        self.deaths = 0;
        self.coins.clear();
        self.checkpoint = None;
        self.run_time = 0.0;
        self.speed_index = speed;
        let (max_cam, spawn_x) = self
            .world
            .as_ref()
            .map(|w| ((w.length - VW).max(0.0), w.spawn_x))
            .unwrap_or((0.0, 100.0));
        self.cam_x = (spawn_x - VW * 0.30).clamp(0.0, max_cam);
        self.flash = 0.0;
        self.shake = 0.0;
        self.dead_timer = 0.0;
        self.acc = 0.0;
        self.particles.clear();
        self.reset_run();
        self.input = InputState::default();
        self.audio
            .play_music(MusicKind::for_theme(theme_index));
        self.mouse_clicked = false;
    }

    pub fn reset_run(&mut self) {
        let Some(w) = &mut self.world else {
            self.player = None;
            return;
        };
        self.coins.clear();
        self.checkpoint = None;
        self.speed_index = w.def.speed.min(4);
        self.particles.clear();
        let max_cam = (w.length - VW).max(0.0);
        self.cam_x = (w.spawn_x - VW * 0.30).clamp(0.0, max_cam);
        self.flash = 0.0;
        self.dead_timer = 0.0;
        for c in &mut w.checks {
            c.done = false;
        }
        self.player = Some(Player::spawn(w.spawn_x, w.spawn_y, self.speed_index));
    }

    pub fn restart_run(&mut self) {
        if self.world.is_none() {
            return;
        }
        self.attempts += 1;
        if self.practice && self.checkpoint.is_some() {
            self.respawn_at_checkpoint();
        } else {
            self.reset_run();
        }
        self.state = State::Playing;
        self.dead_timer = 0.0;
        self.flash = 0.0;
        self.input.held = false;
        self.audio.play_music(self.level_music_kind());
    }

    fn level_music_kind(&self) -> MusicKind {
        match &self.world {
            Some(w) => MusicKind::for_theme(w.theme_index),
            None => MusicKind::Menu,
        }
    }

    pub fn respawn_at_checkpoint(&mut self) {
        let Some(c) = self.checkpoint else {
            self.reset_run();
            return;
        };
        let y = c
            .y
            .clamp(CEIL_Y + c.mode.radius() + 6.0, GROUND_Y - c.mode.radius() - 6.0);
        self.speed_index = c.speed.min(4);
        self.player = Some(Player {
            x: c.x,
            y,
            vy: 0.0,
            rot: c.rot,
            grounded: false,
            was_grounded: false,
            r: c.mode.radius(),
            mode: c.mode,
            gravity_dir: c.gravity_dir,
            air_time: 0.0,
            jump_hold: false,
            dash: 0.0,
            trail: Vec::new(),
            prev_x: c.x,
        });
        self.particles.clear();
        self.particles
            .burst(c.x, y, 18, c.mode.color(), 240.0, 6.0, 0.7, 200.0);
        self.flash = 0.32;
        self.flash_color = c.mode.color();
        let max_cam = self
            .world
            .as_ref()
            .map(|w| (w.length - VW).max(0.0))
            .unwrap_or(0.0);
        self.cam_x = (c.x - VW * 0.3).clamp(0.0, max_cam);
        self.dead_timer = 0.0;
        self.audio.play_sfx(Sfx::Portal);
    }

    pub fn die(&mut self) {
        if self.state != State::Playing {
            return;
        }
        let Some(p) = &self.player else {
            return;
        };
        let (x, y, col) = (p.x, p.y, p.mode.color());
        self.state = State::Dead;
        self.dead_timer = 0.72;
        self.deaths += 1;
        self.particles.explosion(x, y, col);
        self.shake = 1.0;
        self.flash = 0.8;
        self.flash_color = rgb(0xff4d6d);
        self.audio.play_sfx(Sfx::Death);
        self.save_progress(false);
    }

    pub fn complete(&mut self) {
        if self.state != State::Playing {
            return;
        }
        self.state = State::Complete;
        if let Some(p) = &mut self.player {
            p.grounded = false;
        }
        self.flash = 0.45;
        self.flash_color = WHITE;
        if let Some(p) = &self.player {
            let wcol = self.world.as_ref().map(|w| w.color).unwrap_or(WHITE);
            self.particles.burst_opts(
                p.x,
                p.y,
                40,
                &[wcol, WHITE, rgb(0xffe45e)],
                500.0,
                8.0,
                1.1,
                300.0,
                0,
                None,
                1.0,
            );
        }
        self.audio.play_sfx(Sfx::Win);
        let prev = self
            .world
            .as_ref()
            .map(|w| self.save.record_of(&w.id))
            .unwrap_or_default();
        self.complete_first_clear = !prev.done;
        self.complete_new_record = self.attempts == 1 && !self.practice;
        self.save_progress(true);
    }

    pub fn save_progress(&mut self, done: bool) {
        let Some(w) = &self.world else {
            return;
        };
        let id = w.id.clone();
        if self.practice || id == "custom" {
            return;
        }
        let pct = if done {
            100
        } else {
            (self.percent() * 100.0).floor() as u32
        };
        let mut rec: Record = self.save.record_of(&id);
        rec.best = rec.best.max(pct);
        if done {
            rec.done = true;
            rec.best = 100;
            for c in &self.coins {
                if !rec.coins.contains(c) {
                    rec.coins.push(*c);
                }
            }
        }
        self.save.set_record(&id, rec);
        self.save.persist();
    }

    pub fn percent(&self) -> f32 {
        let Some(w) = &self.world else {
            return 0.0;
        };
        let Some(p) = &self.player else {
            return 0.0;
        };
        let denom = w.finish_x - w.spawn_x;
        if denom <= 0.0 {
            1.0
        } else {
            ((p.x - w.spawn_x) / denom).clamp(0.0, 1.0)
        }
    }

    pub fn toggle_pause(&mut self) {
        if self.state == State::Playing {
            self.state = State::Paused;
            self.input.held = false;
        } else if self.state == State::Paused {
            self.state = State::Playing;
        }
    }

    pub fn set_practice(&mut self, value: bool) {
        self.practice = value;
        if self.practice {
            if let Some(p) = &self.player {
                self.checkpoint = Some(Checkpoint {
                    x: p.x,
                    y: p.y,
                    mode: p.mode,
                    gravity_dir: p.gravity_dir,
                    speed: self.speed_index,
                    rot: p.rot,
                });
            }
        }
    }

    pub fn toggle_practice(&mut self) {
        self.set_practice(!self.practice);
    }

    pub fn enter_menu(&mut self) {
        self.state = State::Menu;
        self.world = None;
        self.player = None;
        self.checkpoint = None;
        self.coins.clear();
        self.particles.clear();
        self.level_index = -1;
        self.practice = false;
        self.input = InputState::default();
        self.audio.play_music(MusicKind::Menu);
    }

    pub fn set_toast(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            t: 1.7,
        });
    }

    fn play_events(&mut self, ev: &Events) {
        for s in &ev.sfx {
            self.audio.play_sfx(*s);
        }
        if let Some(t) = &ev.toast {
            self.set_toast(t.clone());
        }
        if let Some((col, amount)) = ev.flash {
            self.flash = amount;
            self.flash_color = col;
        }
    }

    fn simulate_step(&mut self, dt: f32) -> Events {
        let mut ev = Events::default();
        let Self {
            world,
            player,
            particles,
            input,
            coins,
            checkpoint,
            speed_index,
            practice,
            time,
            cam_x,
            ..
        } = self;
        let (Some(w), Some(p)) = (world.as_mut(), player.as_mut()) else {
            return ev;
        };
        *cam_x = (p.x - VW * 0.30).clamp(0.0, (w.length - VW).max(0.0));
        let mut spd = *speed_index;
        input.press_buffer = (input.press_buffer - dt).max(0.0);
        let prev_x = p.x;
        if update_player(p, w, input, particles, *time, spd, dt, &mut ev.sfx) {
            ev.died = true;
            return ev;
        }
        handle_triggers(p, w, prev_x, &mut spd, particles, &mut ev, *time);
        if !ev.completed {
            handle_pickups(
                p,
                w,
                coins,
                *practice,
                checkpoint,
                particles,
                &mut ev,
                *time,
                spd,
            );
        }
        *speed_index = spd;
        if p.x >= w.finish_x {
            ev.completed = true;
        }
        ev
    }

    pub fn update_playing(&mut self, dt: f32) {
        self.run_time += dt as f64;
        self.acc += dt;
        const STEP: f32 = 1.0 / 120.0;
        let mut guard = 0;
        while self.acc >= STEP && guard < 12 {
            let ev = self.simulate_step(STEP);
            self.play_events(&ev);
            if ev.died {
                self.die();
                self.acc = 0.0;
                break;
            }
            if ev.completed {
                self.complete();
                self.acc = 0.0;
                break;
            }
            self.acc -= STEP;
            guard += 1;
        }
    }

    pub fn update_dead(&mut self, dt: f32) {
        self.particles.update(dt);
        self.dead_timer -= dt;
        if self.dead_timer <= 0.0 {
            self.attempts += 1;
            if self.practice && self.checkpoint.is_some() {
                self.respawn_at_checkpoint();
            } else {
                self.reset_run();
            }
            self.state = State::Playing;
            self.flash = 0.0;
            self.input.held = false;
            self.audio.play_music(self.level_music_kind());
        }
    }

    pub fn update_complete(&mut self, dt: f32) {
        self.particles.update(dt);
        if let Some(p) = &mut self.player {
            p.rot += dt * 0.6;
        }
    }
}

pub fn _unused(_: &GameObject) {}
