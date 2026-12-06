//! In-game level editor: tool palette, placement, erasing, gaps, saving and testing.
use crate::consts::*;
use crate::levels::{LevelDef, ObjDef};
use crate::{App, State};
use macroquad::prelude::*;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Place(ObjType),
    Gap,
    Erase,
}

pub const TOOLS: [(Tool, &str); 28] = [
    (Tool::Place(ObjType::Spike), "SPIKE"),
    (Tool::Place(ObjType::SpikeDown), "SPIKE DN"),
    (Tool::Place(ObjType::Block), "BLOCK"),
    (Tool::Place(ObjType::Slab), "SLAB"),
    (Tool::Place(ObjType::Saw), "SAW"),
    (Tool::Place(ObjType::Coin), "COIN"),
    (Tool::Place(ObjType::Check), "CHECK"),
    (Tool::Place(ObjType::OrbY), "ORB Y"),
    (Tool::Place(ObjType::OrbB), "ORB B"),
    (Tool::Place(ObjType::OrbP), "ORB P"),
    (Tool::Place(ObjType::PadY), "PAD Y"),
    (Tool::Place(ObjType::PadP), "PAD P"),
    (Tool::Place(ObjType::PortalCube), "CUBE"),
    (Tool::Place(ObjType::PortalShip), "SHIP"),
    (Tool::Place(ObjType::PortalBall), "BALL"),
    (Tool::Place(ObjType::PortalUfo), "UFO"),
    (Tool::Place(ObjType::PortalWave), "WAVE"),
    (Tool::Place(ObjType::PortalRobot), "ROBOT"),
    (Tool::Place(ObjType::PortalSpider), "SPIDER"),
    (Tool::Place(ObjType::PortalGrav), "GRAV UP"),
    (Tool::Place(ObjType::PortalGravDown), "GRAV DN"),
    (Tool::Place(ObjType::PortalSpeed0), "SPD 1"),
    (Tool::Place(ObjType::PortalSpeed1), "SPD 2"),
    (Tool::Place(ObjType::PortalSpeed2), "SPD 3"),
    (Tool::Place(ObjType::PortalSpeed3), "SPD 4"),
    (Tool::Place(ObjType::Finish), "GOAL"),
    (Tool::Gap, "GAP"),
    (Tool::Erase, "ERASE"),
];

pub struct Editor {
    pub cam_x: f32,
    pub tool: Tool,
    pub objects: Vec<ObjDef>,
    pub gaps: BTreeSet<i32>,
    pub finish: Option<ObjDef>,
    pub next_coin_id: i32,
    pub name: String,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            cam_x: 0.0,
            tool: Tool::Place(ObjType::Spike),
            objects: Vec::new(),
            gaps: BTreeSet::new(),
            finish: None,
            next_coin_id: 1,
            name: "Custom Level".into(),
        }
    }
}

impl Editor {
    pub fn from_saved(saved: Option<&LevelDef>) -> Self {
        let mut ed = Editor::default();
        let Some(def) = saved else {
            return ed;
        };
        ed.name = def.name.clone();
        for obj in &def.objects {
            if obj.kind == ObjType::Finish {
                ed.finish = Some(obj.clone());
            } else {
                ed.objects.push(obj.clone());
            }
        }
        for (x, w) in &def.gaps {
            for i in 0..*w {
                ed.gaps.insert(*x as i32 + i as i32);
            }
        }
        ed.next_coin_id = 1 + ed
            .objects
            .iter()
            .filter(|o| o.kind == ObjType::Coin)
            .map(|o| o.id)
            .max()
            .unwrap_or(0);
        ed
    }

    pub fn extent_tiles(&self) -> f32 {
        let mut max_x = 60.0f32;
        for o in &self.objects {
            max_x = max_x.max(o.x + o.w + 14.0);
        }
        if let Some(f) = &self.finish {
            max_x = max_x.max(f.x + 14.0);
        }
        if let Some(g) = self.gaps.iter().next_back() {
            max_x = max_x.max(*g as f32 + 14.0);
        }
        max_x
    }

    pub fn max_cam(&self) -> f32 {
        (self.extent_tiles() * TILE - VW * 0.75).max(0.0)
    }

    pub fn to_level_def(&self) -> LevelDef {
        let mut objects = self.objects.clone();
        if let Some(f) = &self.finish {
            objects.push(f.clone());
        }
        let mut gaps: Vec<(usize, usize)> = Vec::new();
        let mut iter = self.gaps.iter().copied().peekable();
        while let Some(start) = iter.next() {
            let mut end = start;
            while let Some(next) = iter.peek() {
                if *next == end + 1 {
                    end = *next;
                    iter.next();
                } else {
                    break;
                }
            }
            gaps.push((start.max(0) as usize, (end - start + 1).max(1) as usize));
        }
        let length = (self.extent_tiles().ceil() as usize).clamp(60, 600);
        LevelDef {
            id: "custom".into(),
            name: if self.name.is_empty() {
                "Custom Level".into()
            } else {
                self.name.clone()
            },
            color: "#38e8ff".into(),
            bg: 4,
            speed: 1,
            length,
            gaps,
            objects,
        }
    }

    pub fn place(&mut self, tx: i32, ty: i32, sfx: &mut bool) {
        if tx < 0 || ty < 0 || ty > 14 {
            return;
        }
        match self.tool {
            Tool::Erase => {
                self.erase(tx, ty);
            }
            Tool::Gap => {
                if tx >= 4 {
                    if !self.gaps.remove(&tx) {
                        self.gaps.insert(tx);
                    }
                }
            }
            Tool::Place(ObjType::Finish) => {
                self.finish = Some(ObjDef::new(ObjType::Finish, tx as f32, ty.min(12) as f32));
                *sfx = true;
            }
            Tool::Place(kind) => {
                let mut o = ObjDef::new(kind, tx as f32, ty as f32);
                if kind == ObjType::Saw {
                    o.r = 1.0;
                }
                if kind == ObjType::Block {
                    o.w = 1.0;
                    o.h = 1.0;
                }
                if kind == ObjType::Slab {
                    o.w = 2.0;
                    o.h = 0.5;
                }
                if kind == ObjType::Coin {
                    o.id = self.next_coin_id;
                    self.next_coin_id += 1;
                }
                self.objects.push(o);
                *sfx = true;
            }
        }
    }

    pub fn erase(&mut self, tx: i32, ty: i32) {
        let mut best: Option<usize> = None;
        let mut best_d = 1.6f32;
        for (i, o) in self.objects.iter().enumerate() {
            let d = (o.x - tx as f32).abs() + (o.y - ty as f32).abs();
            if d < best_d {
                best_d = d;
                best = Some(i);
            }
        }
        if let Some(i) = best {
            self.objects.remove(i);
            return;
        }
        if let Some(f) = &self.finish {
            if (f.x - tx as f32).abs() <= 1.0 && (f.y - ty as f32).abs() <= 1.0 {
                self.finish = None;
                return;
            }
        }
        self.gaps.remove(&tx);
    }
}

/* ===================== EDITOR UI GEOMETRY ===================== */

pub fn back_rect() -> Rect {
    Rect::new(10.0, 7.0, 100.0, 30.0)
}
pub fn clear_rect() -> Rect {
    Rect::new(586.0, 7.0, 100.0, 30.0)
}
pub fn save_rect() -> Rect {
    Rect::new(694.0, 7.0, 100.0, 30.0)
}
pub fn test_rect() -> Rect {
    Rect::new(802.0, 7.0, 128.0, 30.0)
}
pub fn palette_rect() -> Rect {
    Rect::new(798.0, 48.0, 154.0, 388.0)
}
pub fn palette_cells() -> Vec<(Rect, usize)> {
    let mut out = Vec::with_capacity(TOOLS.len());
    for (i, _) in TOOLS.iter().enumerate() {
        let col = i / 14;
        let row = i % 14;
        let x = 802.0 + col as f32 * 74.0;
        let y = 50.0 + row as f32 * 27.0;
        out.push((Rect::new(x, y, 72.0, 25.0), i));
    }
    out
}

pub fn point_in_rect(p: Vec2, r: Rect) -> bool {
    p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h
}

pub fn ui_blocking(p: Vec2) -> bool {
    p.y < 48.0 || point_in_rect(p, palette_rect())
}

/* ===================== APP HOOKS ===================== */

impl App {
    pub fn enter_editor(&mut self) {
        self.state = State::Editor;
        self.world = None;
        self.player = None;
        self.checkpoint = None;
        self.particles.clear();
        self.cam_x = 0.0;
        self.input.held = false;
        self.audio.play_music(crate::audio::MusicKind::Menu);
    }

    pub fn exit_editor(&mut self) {
        self.state = State::Menu;
        self.audio.play_music(crate::audio::MusicKind::Menu);
    }

    pub fn editor_save(&mut self) {
        let def = self.editor.to_level_def();
        self.save.custom_level = Some(def);
        self.save.persist();
        self.audio.play_sfx(crate::audio::Sfx::Click);
        self.set_toast("LEVEL SAVED");
    }

    pub fn editor_clear(&mut self) {
        if !self.editor.objects.is_empty() || !self.editor.gaps.is_empty() || self.editor.finish.is_some()
        {
            self.editor.objects.clear();
            self.editor.gaps.clear();
            self.editor.finish = None;
            self.editor.next_coin_id = 1;
            self.set_toast("CANVAS CLEARED");
        }
    }

    pub fn editor_test(&mut self) {
        let def = self.editor.to_level_def();
        self.start_custom(def, false);
    }

    pub fn update_editor(&mut self, dt: f32) {
        let right = is_key_down(KeyCode::D) || is_key_down(KeyCode::Right);
        let left = is_key_down(KeyCode::A) || is_key_down(KeyCode::Left);
        let pan = (right as i32 - left as i32) as f32;
        if pan != 0.0 {
            self.editor.cam_x =
                (self.editor.cam_x + pan * 700.0 * dt).clamp(0.0, self.editor.max_cam());
        }
        let wheel = self.wheel;
        if wheel.x.abs() > 0.0 || wheel.y.abs() > 0.0 {
            self.editor.cam_x = (self.editor.cam_x + (wheel.x + wheel.y) * 120.0)
                .clamp(0.0, self.editor.max_cam());
        }

        if self.mouse.y > 48.0 && !point_in_rect(self.mouse, palette_rect()) {
            let world = vec2(self.mouse.x + self.editor.cam_x, self.mouse.y);
            let tx = (world.x / TILE).floor() as i32;
            let ty = (world.y / TILE).floor() as i32;

            if self.right_clicked {
                self.editor.erase(tx, ty);
                self.audio.play_sfx(crate::audio::Sfx::Click);
            } else if self.mouse_clicked {
                let mut sfx = false;
                self.editor.place(tx, ty, &mut sfx);
                if sfx {
                    self.audio.play_sfx(crate::audio::Sfx::Click);
                }
            }
        }
    }
}
