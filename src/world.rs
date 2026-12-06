//! World building from level data plus procedural backdrop data.
use crate::consts::*;
use crate::levels::{LevelDef, ObjDef};
use macroquad::prelude::*;

#[derive(Clone, Debug)]
pub struct GameObject {
    pub kind: ObjType,
    pub id: i32,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub cx: f32,
    pub cy: f32,
    pub by: f32,
    pub top_y: f32,
    pub r: f32,
    pub decor_kind: i32,
    pub done: bool,
    pub cool_until: f64,
}

impl GameObject {
    fn blank(kind: ObjType, id: i32, x: f32, y: f32) -> Self {
        Self {
            kind,
            id,
            x,
            y,
            w: TILE,
            h: TILE,
            cx: x + TILE * 0.5,
            cy: y + TILE * 0.5,
            by: y + TILE,
            top_y: y,
            r: TILE,
            decor_kind: 0,
            done: false,
            cool_until: 0.0,
        }
    }
}

pub struct World {
    pub def: LevelDef,
    pub id: String,
    pub name: String,
    pub color: Color,
    pub theme: Theme,
    pub theme_index: usize,
    pub length: f32,
    pub finish_x: f32,
    pub spawn_x: f32,
    pub spawn_y: f32,
    pub floor_segs: Vec<(f32, f32)>,
    pub solids: Vec<GameObject>,
    pub hazards: Vec<GameObject>,
    pub coins: Vec<GameObject>,
    pub checks: Vec<GameObject>,
    pub orbs: Vec<GameObject>,
    pub pads: Vec<GameObject>,
    pub portals: Vec<GameObject>,
    pub decor: Vec<GameObject>,
    pub finish: Option<GameObject>,
    pub total_coins: usize,
}

pub fn make_obj(raw: &ObjDef, idx: usize) -> GameObject {
    let x = raw.x * TILE;
    let y = raw.y * TILE;
    let id = if raw.id >= 0 { raw.id } else { idx as i32 };
    let mut o = GameObject::blank(raw.kind, id, x, y);
    o.decor_kind = raw.decor_kind;
    match raw.kind {
        ObjType::Block => {
            o.w = raw.w * TILE;
            o.h = raw.h * TILE;
        }
        ObjType::Slab => {
            o.w = raw.w * TILE;
            o.h = 12.0;
            o.y = y + TILE * 0.55;
        }
        ObjType::Spike => {
            o.cx = x + TILE * 0.5;
            o.by = y + TILE;
            o.top_y = y;
        }
        ObjType::SpikeDown => {
            o.cx = x + TILE * 0.5;
            o.by = y;
            o.top_y = y + TILE;
        }
        ObjType::Saw => {
            o.cx = x + TILE * 0.5;
            o.cy = y + TILE * 0.5;
            o.r = raw.r * TILE;
        }
        ObjType::OrbY | ObjType::OrbB | ObjType::OrbP => {
            o.cx = x + TILE * 0.5;
            o.cy = y + TILE * 0.5;
            o.r = 19.0;
        }
        ObjType::PadY | ObjType::PadP => {
            o.cx = x + TILE * 0.5;
            o.by = y + TILE;
            o.w = TILE;
        }
        ObjType::Check => {
            o.cx = x + TILE * 0.5;
            o.y = y;
            o.by = GROUND_Y;
        }
        ObjType::Coin => {
            o.cx = x + TILE * 0.5;
            o.cy = y + TILE * 0.5;
            o.r = 16.0;
        }
        ObjType::Finish => {
            o.cx = x + TILE * 0.5;
        }
        ObjType::Decor => {}
        k if k.is_portal() => {
            o.cx = x + TILE * 0.5;
            o.cy = y + TILE * 1.5;
        }
        _ => {}
    }
    o
}

pub fn build_world(def: &LevelDef) -> World {
    let length_tiles = def.length.max(60);
    let theme_index = def.bg % THEMES.len();
    let mut world = World {
        def: def.clone(),
        id: if def.id.is_empty() {
            "custom".into()
        } else {
            def.id.clone()
        },
        name: def.name.clone(),
        color: hex_color(&def.color),
        theme: THEMES[theme_index],
        theme_index,
        length: length_tiles as f32 * TILE,
        finish_x: (length_tiles.saturating_sub(5)) as f32 * TILE,
        spawn_x: 120.0,
        spawn_y: GROUND_Y - 15.0,
        floor_segs: Vec::new(),
        solids: Vec::new(),
        hazards: Vec::new(),
        coins: Vec::new(),
        checks: Vec::new(),
        orbs: Vec::new(),
        pads: Vec::new(),
        portals: Vec::new(),
        decor: Vec::new(),
        finish: None,
        total_coins: 0,
    };

    // Floor segments derived from gap ranges (tile coordinates).
    let mut gaps: Vec<(usize, usize)> = def
        .gaps
        .iter()
        .copied()
        .filter(|g| g.1 > 0)
        .collect();
    gaps.sort_by_key(|g| g.0);
    let mut cursor = 0usize;
    let mut segs: Vec<(usize, usize)> = Vec::new();
    for (gx, gw) in gaps {
        if gx > cursor {
            segs.push((cursor, gx));
        }
        cursor = cursor.max(gx + gw);
    }
    if cursor < length_tiles {
        segs.push((cursor, length_tiles));
    }
    world.floor_segs = segs
        .iter()
        .map(|(a, b)| (*a as f32 * TILE, *b as f32 * TILE))
        .collect();

    for (idx, raw) in def.objects.iter().enumerate() {
        let o = make_obj(raw, idx);
        if o.kind.is_solid() {
            world.solids.push(o);
        } else if o.kind.is_hazard() {
            world.hazards.push(o);
        } else if o.kind == ObjType::Coin {
            world.coins.push(o);
        } else if o.kind == ObjType::Check {
            world.checks.push(o);
        } else if o.kind == ObjType::Finish {
            world.finish_x = o.cx;
            world.finish = Some(o);
        } else if o.kind == ObjType::Decor {
            world.decor.push(o);
        } else if o.kind.is_orb() {
            world.orbs.push(o);
        } else if o.kind.is_pad() {
            world.pads.push(o);
        } else if o.kind.is_portal() {
            world.portals.push(o);
        }
    }
    world.checks.sort_by(|a, b| a.cx.partial_cmp(&b.cx).unwrap());
    world.portals.sort_by(|a, b| a.cx.partial_cmp(&b.cx).unwrap());
    world.total_coins = world.coins.len();
    world
}

impl World {
    pub fn floor_at(&self, x: f32) -> bool {
        for (x0, x1) in &self.floor_segs {
            if x >= *x0 && x <= *x1 {
                return true;
            }
            if *x0 > x {
                break;
            }
        }
        false
    }
}

/* ===================== BACKDROP ===================== */

pub struct Star {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub phase: f32,
    pub speed: f32,
}

pub struct Backdrop {
    pub stars: Vec<Star>,
    pub far: Vec<Vec2>,
    pub near: Vec<Vec2>,
}

struct Rng(u32);
impl Rng {
    fn new(seed: u32) -> Self {
        Rng(if seed == 0 { 1 } else { seed })
    }
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0 as f32 / 4294967296.0
    }
}

fn make_stars(seed: u32, count: usize) -> Vec<Star> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(Star {
            x: rng.next() * 1400.0,
            y: rng.next() * 360.0,
            r: rng.next() * 1.8 + 0.4,
            phase: rng.next() * std::f32::consts::TAU,
            speed: rng.next() * 2.0 + 0.4,
        });
    }
    out
}

fn make_mountains(seed: u32, width: f32, base_y: f32, max_h: f32, step: f32) -> Vec<Vec2> {
    let mut rng = Rng::new(seed);
    let mut pts = vec![vec2(0.0, VH), vec2(0.0, base_y)];
    let mut x = 0.0f32;
    let mut guard = 0;
    while x < width && guard < 300 {
        guard += 1;
        let nx = x + step * (0.55 + rng.next() * 0.9);
        let ny = base_y - rng.next() * max_h;
        pts.push(vec2((x + nx) * 0.5, ny));
        pts.push(vec2(nx, base_y - rng.next() * max_h * 0.3));
        x = nx;
    }
    pts.push(vec2(width, VH));
    pts
}

pub fn make_backdrops() -> Vec<Backdrop> {
    (0..THEMES.len())
        .map(|i| Backdrop {
            stars: make_stars(1000 + i as u32 * 77, 80),
            far: make_mountains(200 + i as u32 * 31, 1400.0, 430.0, 170.0, 110.0),
            near: make_mountains(500 + i as u32 * 53, 1200.0, 480.0, 120.0, 80.0),
        })
        .collect()
}
