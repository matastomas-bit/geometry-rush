//! Shared constants, themes, player modes and level-object types.
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

pub const VW: f32 = 960.0;
pub const VH: f32 = 540.0;
pub const TILE: f32 = 40.0;
pub const GROUND_Y: f32 = 480.0;
pub const CEIL_Y: f32 = 40.0;

pub const SPEEDS: [f32; 5] = [8.4, 10.4, 12.9, 15.6, 19.0];
pub const SPEED_NAMES: [&str; 5] = ["SLOW", "NORMAL", "FAST", "FASTER", "INSANE"];
pub const DIFFICULTY: [&str; 9] = [
    "EASY",
    "NORMAL",
    "HARD",
    "HARDER",
    "EXPERT",
    "EXPERT+",
    "INSANE",
    "EXTREME",
    "LEGEND",
];

/// Build an opaque color from a 0xRRGGBB literal.
pub const fn rgb(hex: u32) -> Color {
    Color {
        r: ((hex >> 16) & 0xff) as f32 / 255.0,
        g: ((hex >> 8) & 0xff) as f32 / 255.0,
        b: (hex & 0xff) as f32 / 255.0,
        a: 1.0,
    }
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

pub fn hex_color(s: &str) -> Color {
    let s = s.trim_start_matches('#');
    if s.len() >= 6 {
        if let Ok(v) = u32::from_str_radix(&s[..6], 16) {
            return rgb(v);
        }
    }
    rgb(0x38e8ff)
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub sky: [Color; 3],
    pub accent: Color,
    pub deep: Color,
    pub floor: Color,
    pub star: Color,
    pub mount1: Color,
    pub mount2: Color,
    pub glow: Color,
}

pub const THEMES: [Theme; 5] = [
    Theme {
        sky: [rgb(0x050b1c), rgb(0x0a2340), rgb(0x0d3d52)],
        accent: rgb(0x38e8ff),
        deep: rgb(0x071120),
        floor: rgb(0x0a1828),
        star: rgb(0xbff2ff),
        mount1: rgb(0x0b2038),
        mount2: rgb(0x081726),
        glow: rgb(0x1fc9ea),
    },
    Theme {
        sky: [rgb(0x160812), rgb(0x331021), rgb(0x5a1c1d)],
        accent: rgb(0xff8a3d),
        deep: rgb(0x150a10),
        floor: rgb(0x1a0d14),
        star: rgb(0xffd9a8),
        mount1: rgb(0x2a101c),
        mount2: rgb(0x1a0912),
        glow: rgb(0xff7a2f),
    },
    Theme {
        sky: [rgb(0x0a0518), rgb(0x1b0b38), rgb(0x2c1152)],
        accent: rgb(0xb07bff),
        deep: rgb(0x0b0718),
        floor: rgb(0x130b26),
        star: rgb(0xe0ccff),
        mount1: rgb(0x1e1038),
        mount2: rgb(0x120a24),
        glow: rgb(0x8f5bff),
    },
    Theme {
        sky: [rgb(0x04140e), rgb(0x06251a), rgb(0x073628)],
        accent: rgb(0x58ff9a),
        deep: rgb(0x04120d),
        floor: rgb(0x071c14),
        star: rgb(0xc9ffe2),
        mount1: rgb(0x0a2419),
        mount2: rgb(0x061510),
        glow: rgb(0x31d97b),
    },
    Theme {
        sky: [rgb(0x170414), rgb(0x2c0920), rgb(0x4a0d2c)],
        accent: rgb(0xff3fa4),
        deep: rgb(0x170511),
        floor: rgb(0x220a19),
        star: rgb(0xffc7e3),
        mount1: rgb(0x2c0d21),
        mount2: rgb(0x1a0613),
        glow: rgb(0xe92889),
    },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Cube,
    Ship,
    Ball,
    Ufo,
    Wave,
    Robot,
    Spider,
}

impl Mode {
    pub const ALL: [Mode; 7] = [
        Mode::Cube,
        Mode::Ship,
        Mode::Ball,
        Mode::Ufo,
        Mode::Wave,
        Mode::Robot,
        Mode::Spider,
    ];

    pub fn radius(self) -> f32 {
        match self {
            Mode::Cube => 15.0,
            Mode::Ship => 12.0,
            Mode::Ball => 15.0,
            Mode::Ufo => 13.0,
            Mode::Wave => 10.0,
            Mode::Robot => 15.0,
            Mode::Spider => 12.0,
        }
    }

    pub fn color(self) -> Color {
        match self {
            Mode::Cube => rgb(0xffe45e),
            Mode::Ship => rgb(0xff8a3d),
            Mode::Ball => rgb(0x58ff9a),
            Mode::Ufo => rgb(0xb07bff),
            Mode::Wave => rgb(0xffe45e),
            Mode::Robot => rgb(0xff5c5c),
            Mode::Spider => rgb(0x9aa8ff),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Mode::Cube => "CUBE",
            Mode::Ship => "SHIP",
            Mode::Ball => "BALL",
            Mode::Ufo => "UFO",
            Mode::Wave => "WAVE",
            Mode::Robot => "ROBOT",
            Mode::Spider => "SPIDER",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjType {
    Block,
    Slab,
    Spike,
    SpikeDown,
    Saw,
    OrbY,
    OrbB,
    OrbP,
    PadY,
    PadP,
    PortalCube,
    PortalShip,
    PortalBall,
    PortalUfo,
    PortalWave,
    PortalRobot,
    PortalSpider,
    PortalGrav,
    PortalGravDown,
    PortalSpeed0,
    PortalSpeed1,
    PortalSpeed2,
    PortalSpeed3,
    PortalSpeed4,
    Check,
    Coin,
    Finish,
    Decor,
}

impl ObjType {
    pub fn is_solid(self) -> bool {
        matches!(self, ObjType::Block | ObjType::Slab)
    }

    pub fn is_hazard(self) -> bool {
        matches!(self, ObjType::Spike | ObjType::SpikeDown | ObjType::Saw)
    }

    pub fn is_orb(self) -> bool {
        matches!(self, ObjType::OrbY | ObjType::OrbB | ObjType::OrbP)
    }

    pub fn is_pad(self) -> bool {
        matches!(self, ObjType::PadY | ObjType::PadP)
    }

    pub fn is_portal(self) -> bool {
        matches!(
            self,
            ObjType::PortalCube
                | ObjType::PortalShip
                | ObjType::PortalBall
                | ObjType::PortalUfo
                | ObjType::PortalWave
                | ObjType::PortalRobot
                | ObjType::PortalSpider
                | ObjType::PortalGrav
                | ObjType::PortalGravDown
                | ObjType::PortalSpeed0
                | ObjType::PortalSpeed1
                | ObjType::PortalSpeed2
                | ObjType::PortalSpeed3
                | ObjType::PortalSpeed4
        )
    }

    pub fn portal_mode(self) -> Option<Mode> {
        match self {
            ObjType::PortalCube => Some(Mode::Cube),
            ObjType::PortalShip => Some(Mode::Ship),
            ObjType::PortalBall => Some(Mode::Ball),
            ObjType::PortalUfo => Some(Mode::Ufo),
            ObjType::PortalWave => Some(Mode::Wave),
            ObjType::PortalRobot => Some(Mode::Robot),
            ObjType::PortalSpider => Some(Mode::Spider),
            _ => None,
        }
    }

    pub fn speed_index(self) -> Option<usize> {
        match self {
            ObjType::PortalSpeed0 => Some(0),
            ObjType::PortalSpeed1 => Some(1),
            ObjType::PortalSpeed2 => Some(2),
            ObjType::PortalSpeed3 => Some(3),
            ObjType::PortalSpeed4 => Some(4),
            _ => None,
        }
    }

    pub fn is_gravity_portal(self) -> bool {
        matches!(self, ObjType::PortalGrav | ObjType::PortalGravDown)
    }

    pub fn portal_color(self) -> Color {
        match self {
            ObjType::PortalCube => rgb(0x38e8ff),
            ObjType::PortalShip => rgb(0xff8a3d),
            ObjType::PortalBall => rgb(0x58ff9a),
            ObjType::PortalUfo => rgb(0xb07bff),
            ObjType::PortalWave => rgb(0xffe45e),
            ObjType::PortalRobot => rgb(0xff5c5c),
            ObjType::PortalSpider => rgb(0x9aa8ff),
            ObjType::PortalGrav => rgb(0xffe45e),
            ObjType::PortalGravDown => rgb(0x8f9dff),
            ObjType::PortalSpeed0 | ObjType::PortalSpeed1 => rgb(0x7bffb0),
            ObjType::PortalSpeed2 => rgb(0xffe45e),
            ObjType::PortalSpeed3 => rgb(0xff8a3d),
            ObjType::PortalSpeed4 => rgb(0xff3fa4),
            _ => WHITE,
        }
    }

    pub fn portal_label(self) -> &'static str {
        match self {
            ObjType::PortalCube => "C",
            ObjType::PortalShip => "R",
            ObjType::PortalBall => "B",
            ObjType::PortalUfo => "U",
            ObjType::PortalWave => "W",
            ObjType::PortalRobot => "RB",
            ObjType::PortalSpider => "S",
            ObjType::PortalGrav => "^",
            ObjType::PortalGravDown => "v",
            ObjType::PortalSpeed0 => "x1",
            ObjType::PortalSpeed1 => "x2",
            ObjType::PortalSpeed2 => "x3",
            ObjType::PortalSpeed3 => "x4",
            ObjType::PortalSpeed4 => "MAX",
            _ => "?",
        }
    }
}

pub fn clamp_f(v: f32, a: f32, b: f32) -> f32 {
    if v < a {
        a
    } else if v > b {
        b
    } else {
        v
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
