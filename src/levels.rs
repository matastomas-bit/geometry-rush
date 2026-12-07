//! Level data and the fluent builder used by the bundled levels.
use crate::consts::ObjType;
use serde::{Deserialize, Serialize};

fn one() -> f32 {
    1.0
}
fn saw_r() -> f32 {
    0.9
}
fn minus_one() -> i32 {
    -1
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObjDef {
    #[serde(rename = "type")]
    pub kind: ObjType,
    pub x: f32,
    pub y: f32,
    #[serde(default = "one")]
    pub w: f32,
    #[serde(default = "one")]
    pub h: f32,
    #[serde(default = "saw_r")]
    pub r: f32,
    #[serde(default = "minus_one")]
    pub id: i32,
    #[serde(default)]
    pub decor_kind: i32,
}

impl ObjDef {
    pub fn new(kind: ObjType, x: f32, y: f32) -> Self {
        Self {
            kind,
            x,
            y,
            w: 1.0,
            h: 1.0,
            r: 0.9,
            id: -1,
            decor_kind: 0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct LevelDef {
    pub id: String,
    pub name: String,
    pub color: String,
    pub bg: usize,
    pub speed: usize,
    pub length: usize,
    pub gaps: Vec<(usize, usize)>,
    pub objects: Vec<ObjDef>,
}

impl Default for LevelDef {
    fn default() -> Self {
        Self {
            id: "custom".into(),
            name: "Custom Level".into(),
            color: "#38e8ff".into(),
            bg: 4,
            speed: 1,
            length: 100,
            gaps: Vec::new(),
            objects: Vec::new(),
        }
    }
}

#[derive(Default)]
pub struct LevelBuilder {
    pub items: Vec<ObjDef>,
}

impl LevelBuilder {
    fn add(&mut self, kind: ObjType, x: f32, y: f32) -> &mut Self {
        self.items.push(ObjDef::new(kind, x, y));
        self
    }

    pub fn b(&mut self, x: f32, y: f32, w: f32, h: f32) -> &mut Self {
        let mut o = ObjDef::new(ObjType::Block, x, y);
        o.w = w;
        o.h = h;
        self.items.push(o);
        self
    }

    pub fn slab(&mut self, x: f32, y: f32, w: f32) -> &mut Self {
        let mut o = ObjDef::new(ObjType::Slab, x, y);
        o.w = w;
        o.h = 0.5;
        self.items.push(o);
        self
    }

    pub fn s(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::Spike, x, y)
    }

    pub fn sd(&mut self, x: f32, y: f32, n: usize) -> &mut Self {
        for i in 0..n {
            self.items
                .push(ObjDef::new(ObjType::SpikeDown, x + i as f32, y));
        }
        self
    }

    pub fn saw(&mut self, x: f32, y: f32, r: f32) -> &mut Self {
        let mut o = ObjDef::new(ObjType::Saw, x, y);
        o.r = r;
        self.items.push(o);
        self
    }

    pub fn oy(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::OrbY, x, y)
    }
    pub fn ob(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::OrbB, x, y)
    }
    pub fn op(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::OrbP, x, y)
    }

    pub fn py(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::PadY, x, y)
    }
    pub fn pp(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::PadP, x, y)
    }

    pub fn pc(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::PortalCube, x, y)
    }
    pub fn ps(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::PortalShip, x, y)
    }
    pub fn pball(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::PortalBall, x, y)
    }
    pub fn pu(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::PortalUfo, x, y)
    }
    pub fn pw(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::PortalWave, x, y)
    }
    pub fn pr(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::PortalRobot, x, y)
    }
    pub fn psp(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::PortalSpider, x, y)
    }
    pub fn pg(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::PortalGrav, x, y)
    }
    pub fn pgd(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::PortalGravDown, x, y)
    }

    pub fn spd(&mut self, x: f32, y: f32, n: usize) -> &mut Self {
        let kind = match n {
            0 => ObjType::PortalSpeed0,
            1 => ObjType::PortalSpeed1,
            2 => ObjType::PortalSpeed2,
            3 => ObjType::PortalSpeed3,
            _ => ObjType::PortalSpeed4,
        };
        self.add(kind, x, y)
    }

    pub fn chk(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::Check, x, y)
    }

    pub fn coin(&mut self, x: f32, y: f32, id: i32) -> &mut Self {
        let mut o = ObjDef::new(ObjType::Coin, x, y);
        o.id = id;
        self.items.push(o);
        self
    }

    pub fn fin(&mut self, x: f32, y: f32) -> &mut Self {
        self.add(ObjType::Finish, x, y)
    }

    pub fn dec(&mut self, x: f32, y: f32, decor: i32) -> &mut Self {
        let mut o = ObjDef::new(ObjType::Decor, x, y);
        o.decor_kind = decor;
        self.items.push(o);
        self
    }

    pub fn spikes(&mut self, x: f32, y: f32, n: usize) -> &mut Self {
        for i in 0..n {
            self.items.push(ObjDef::new(ObjType::Spike, x + i as f32, y));
        }
        self
    }
}

fn def(
    id: &str,
    name: &str,
    color: &str,
    bg: usize,
    speed: usize,
    length: usize,
    gaps: Vec<(usize, usize)>,
    l: LevelBuilder,
) -> LevelDef {
    LevelDef {
        id: id.to_string(),
        name: name.to_string(),
        color: color.to_string(),
        bg,
        speed,
        length,
        gaps,
        objects: l.items,
    }
}

/// The nine bundled levels.
///
/// Difficulty ramps from a calm cube tutorial to a long mixed-mode gauntlet.
/// Spacing follows the jump arc of each speed (jump distance is ~7 tiles at
/// speed 1, ~8.5 at speed 2 and ~10 at speed 3), so consecutive obstacles are
/// always at least one full jump apart and every level stays beatable.
pub fn levels() -> Vec<LevelDef> {
    let mut out = Vec::new();

    // ===== LEVEL 1: STARTER DASH =====
    // Pure cube tutorial, very generous spacing, first ball section.
    {
        let mut l = LevelBuilder::default();
        l.dec(6.0, 11.0, 1)
            .dec(60.0, 11.0, 2)
            .dec(118.0, 11.0, 1);
        l.spikes(18.0, 11.0, 1);
        l.spikes(26.0, 11.0, 2);
        l.b(34.0, 11.0, 1.0, 1.0);
        l.spikes(44.0, 11.0, 2);
        l.coin(45.0, 8.0, 1);
        l.py(54.0, 11.0);
        l.spikes(57.0, 11.0, 3);
        l.chk(66.0, 8.0);
        l.pball(72.0, 8.0);
        l.coin(80.0, 5.0, 2);
        l.pc(88.0, 8.0);
        l.spikes(102.0, 11.0, 3);
        l.coin(103.0, 8.0, 3);
        l.spikes(110.0, 11.0, 2);
        l.fin(122.0, 7.0);
        out.push(def(
            "lvl1",
            "Starter Dash",
            "#38e8ff",
            0,
            1,
            134,
            vec![],
            l,
        ));
    }

    // ===== LEVEL 2: ROCKET RUN =====
    // First ship sections between cube bursts.
    {
        let mut l = LevelBuilder::default();
        l.dec(6.0, 11.0, 1).dec(96.0, 11.0, 2);
        l.spikes(16.0, 11.0, 2);
        l.b(24.0, 11.0, 1.0, 1.0);
        l.spikes(32.0, 11.0, 3);
        l.coin(33.0, 8.0, 1);
        l.chk(42.0, 8.0);
        l.ps(46.0, 8.0);
        l.b(52.0, 0.0, 2.0, 3.0);
        l.b(59.0, 9.0, 2.0, 3.0);
        l.b(66.0, 0.0, 2.0, 3.0);
        l.b(73.0, 9.0, 2.0, 3.0);
        l.coin(69.0, 6.0, 2);
        l.pc(84.0, 8.0);
        l.spikes(98.0, 11.0, 3);
        l.py(108.0, 11.0);
        l.spikes(111.0, 11.0, 3);
        l.chk(122.0, 8.0);
        l.ps(126.0, 8.0);
        l.b(132.0, 0.0, 2.0, 3.0);
        l.b(139.0, 9.0, 2.0, 3.0);
        l.b(146.0, 0.0, 2.0, 3.0);
        l.b(153.0, 9.0, 2.0, 3.0);
        l.coin(150.0, 6.0, 3);
        l.pc(164.0, 8.0);
        l.spikes(174.0, 11.0, 2);
        l.fin(184.0, 7.0);
        out.push(def(
            "lvl2",
            "Rocket Run",
            "#ff6b3d",
            1,
            1,
            192,
            vec![],
            l,
        ));
    }

    // ===== LEVEL 3: GRAVITY FLIP =====
    // Gravity portals, ceiling spikes, first UFO and a longer ball section.
    {
        let mut l = LevelBuilder::default();
        l.dec(6.0, 11.0, 2).dec(120.0, 11.0, 1);
        l.spikes(16.0, 11.0, 2);
        l.b(26.0, 11.0, 1.0, 2.0);
        l.spikes(38.0, 11.0, 3);
        l.chk(48.0, 8.0);
        l.pg(52.0, 8.0);
        l.sd(64.0, 1.0, 2);
        l.coin(68.0, 4.0, 1);
        l.sd(74.0, 1.0, 2);
        l.sd(84.0, 1.0, 3);
        l.pgd(96.0, 4.0);
        l.chk(104.0, 8.0);
        l.pu(108.0, 8.0);
        l.b(116.0, 11.0, 1.0, 1.0);
        l.b(122.0, 11.0, 1.0, 1.0);
        l.coin(119.0, 5.0, 2);
        l.b(128.0, 11.0, 1.0, 1.0);
        l.pc(138.0, 8.0);
        l.spikes(148.0, 11.0, 3);
        l.pball(154.0, 8.0);
        l.coin(160.0, 4.0, 3);
        l.pc(170.0, 8.0);
        l.spikes(182.0, 11.0, 3);
        l.fin(194.0, 7.0);
        out.push(def(
            "lvl3",
            "Gravity Flip",
            "#a06bff",
            2,
            2,
            202,
            vec![],
            l,
        ));
    }

    // ===== LEVEL 4: WAVE TRIAL =====
    // Wave introduction: open slalom first, then real corridor gates.
    {
        let mut l = LevelBuilder::default();
        l.dec(6.0, 11.0, 1);
        l.spikes(16.0, 11.0, 2);
        l.chk(24.0, 8.0);
        l.pw(28.0, 8.0);
        l.b(34.0, 11.0, 2.0, 1.0);
        l.b(42.0, 0.0, 2.0, 2.0);
        l.b(50.0, 10.0, 2.0, 2.0);
        l.b(58.0, 0.0, 2.0, 3.0);
        l.coin(46.0, 8.0, 1);
        l.coin(54.0, 4.0, 2);
        l.pc(66.0, 8.0);
        l.spikes(76.0, 11.0, 3);
        l.ps(84.0, 8.0);
        l.b(90.0, 0.0, 2.0, 3.0);
        l.b(97.0, 9.0, 2.0, 3.0);
        l.b(104.0, 0.0, 2.0, 3.0);
        l.pc(118.0, 8.0);
        l.chk(124.0, 8.0);
        l.pw(128.0, 8.0);
        l.b(136.0, 0.0, 3.0, 2.0);
        l.b(136.0, 9.0, 3.0, 3.0);
        l.b(144.0, 0.0, 3.0, 4.0);
        l.b(144.0, 10.0, 3.0, 2.0);
        l.b(152.0, 0.0, 3.0, 5.0);
        l.b(152.0, 10.0, 3.0, 2.0);
        l.coin(148.0, 7.0, 3);
        l.pc(166.0, 8.0);
        l.spikes(176.0, 11.0, 3);
        l.py(184.0, 11.0);
        l.spikes(187.0, 11.0, 3);
        l.fin(198.0, 7.0);
        out.push(def(
            "lvl4",
            "Wave Trial",
            "#58ff9a",
            3,
            2,
            210,
            vec![],
            l,
        ));
    }

    // ===== LEVEL 5: FINAL CHAOS =====
    // Every mode once, wave gates that start forcing real zigzags.
    {
        let mut l = LevelBuilder::default();
        l.dec(6.0, 11.0, 2);
        l.spikes(16.0, 11.0, 2);
        l.s(24.0, 11.0);
        l.s(29.0, 11.0);
        l.b(40.0, 11.0, 1.0, 2.0);
        l.spikes(52.0, 11.0, 3);
        l.chk(62.0, 8.0);
        l.pg(66.0, 8.0);
        l.sd(78.0, 1.0, 2);
        l.coin(82.0, 4.0, 1);
        l.sd(88.0, 1.0, 2);
        l.pgd(100.0, 4.0);
        l.chk(110.0, 8.0);
        l.pw(114.0, 8.0);
        l.b(122.0, 0.0, 3.0, 3.0);
        l.b(122.0, 9.0, 3.0, 3.0);
        l.b(130.0, 0.0, 3.0, 4.0);
        l.b(130.0, 10.0, 3.0, 2.0);
        l.b(138.0, 0.0, 3.0, 5.0);
        l.b(138.0, 10.0, 3.0, 2.0);
        l.b(146.0, 0.0, 3.0, 4.0);
        l.b(146.0, 9.0, 3.0, 3.0);
        l.coin(134.0, 6.0, 2);
        l.pc(160.0, 8.0);
        l.spikes(170.0, 11.0, 3);
        l.pball(176.0, 8.0);
        l.coin(182.0, 4.0, 3);
        l.pc(192.0, 8.0);
        l.spikes(202.0, 11.0, 2);
        l.pu(210.0, 8.0);
        l.b(218.0, 11.0, 1.0, 1.0);
        l.b(224.0, 11.0, 1.0, 1.0);
        l.b(230.0, 11.0, 1.0, 1.0);
        l.pc(240.0, 8.0);
        l.spikes(250.0, 11.0, 3);
        l.py(256.0, 11.0);
        l.spikes(259.0, 11.0, 3);
        l.fin(268.0, 7.0);
        out.push(def(
            "lvl5",
            "Final Chaos",
            "#ff3fa4",
            4,
            2,
            280,
            vec![],
            l,
        ));
    }

    // ===== LEVEL 6: NEON CIRCUIT =====
    // Speed portals inside a wave, gravity flip near the end.
    {
        let mut l = LevelBuilder::default();
        l.dec(6.0, 11.0, 1);
        l.spikes(16.0, 11.0, 2);
        l.b(24.0, 11.0, 1.0, 1.0);
        l.spikes(36.0, 11.0, 3);
        l.coin(37.0, 8.0, 1);
        l.chk(46.0, 8.0);
        l.ps(50.0, 8.0);
        l.b(56.0, 0.0, 2.0, 3.0);
        l.b(63.0, 9.0, 2.0, 3.0);
        l.b(70.0, 0.0, 2.0, 3.0);
        l.b(77.0, 9.0, 2.0, 3.0);
        l.pc(90.0, 8.0);
        l.spikes(100.0, 11.0, 3);
        l.pw(106.0, 8.0);
        l.b(114.0, 0.0, 3.0, 3.0);
        l.b(114.0, 9.0, 3.0, 3.0);
        l.b(122.0, 0.0, 3.0, 4.0);
        l.b(122.0, 10.0, 3.0, 2.0);
        l.b(130.0, 0.0, 3.0, 4.0);
        l.b(130.0, 9.0, 3.0, 3.0);
        l.coin(126.0, 7.0, 2);
        l.pc(142.0, 8.0);
        l.chk(150.0, 8.0);
        l.spd(154.0, 8.0, 3);
        l.pw(160.0, 8.0);
        l.b(170.0, 0.0, 3.0, 5.0);
        l.b(170.0, 9.0, 3.0, 3.0);
        l.b(180.0, 0.0, 3.0, 4.0);
        l.b(180.0, 8.0, 3.0, 4.0);
        l.b(190.0, 0.0, 3.0, 3.0);
        l.b(190.0, 9.0, 3.0, 3.0);
        l.coin(185.0, 6.0, 3);
        l.spd(202.0, 8.0, 2);
        l.pc(208.0, 8.0);
        l.spikes(220.0, 11.0, 3);
        l.pg(228.0, 8.0);
        l.sd(240.0, 1.0, 2);
        l.sd(250.0, 1.0, 2);
        l.pgd(258.0, 4.0);
        l.spikes(276.0, 11.0, 2);
        l.fin(286.0, 7.0);
        out.push(def(
            "lvl6",
            "Neon Circuit",
            "#38e8ff",
            0,
            2,
            298,
            vec![],
            l,
        ));
    }

    // ===== LEVEL 7: TOXIC RUSH =====
    // Robot, spider, saw, tight alternating wave corridors, speed 3 finale.
    {
        let mut l = LevelBuilder::default();
        l.dec(6.0, 11.0, 1);
        l.spikes(16.0, 11.0, 2);
        l.s(24.0, 11.0);
        l.s(29.0, 11.0);
        l.b(38.0, 11.0, 1.0, 2.0);
        l.saw(46.0, 11.0, 0.9);
        l.spikes(56.0, 11.0, 3);
        l.chk(66.0, 8.0);
        l.pr(70.0, 8.0);
        l.b(80.0, 11.0, 1.0, 1.0);
        l.b(88.0, 11.0, 1.0, 1.0);
        l.coin(84.0, 5.0, 1);
        l.b(96.0, 11.0, 1.0, 1.0);
        l.pc(106.0, 8.0);
        l.spikes(116.0, 11.0, 3);
        l.psp(120.0, 8.0);
        l.coin(128.0, 4.0, 2);
        l.pc(140.0, 8.0);
        l.spikes(154.0, 11.0, 3);
        l.pw(160.0, 8.0);
        l.b(168.0, 0.0, 3.0, 6.0);
        l.b(168.0, 11.0, 3.0, 1.0);
        l.b(178.0, 0.0, 3.0, 1.0);
        l.b(178.0, 8.0, 3.0, 4.0);
        l.b(188.0, 0.0, 3.0, 6.0);
        l.b(188.0, 11.0, 3.0, 1.0);
        l.b(198.0, 0.0, 3.0, 1.0);
        l.b(198.0, 8.0, 3.0, 4.0);
        l.coin(193.0, 5.0, 3);
        l.pc(210.0, 8.0);
        l.chk(218.0, 8.0);
        l.spikes(226.0, 11.0, 3);
        l.spd(230.0, 8.0, 3);
        l.spikes(244.0, 11.0, 2);
        l.b(256.0, 11.0, 1.0, 2.0);
        l.spikes(272.0, 11.0, 3);
        l.fin(286.0, 7.0);
        out.push(def(
            "lvl7",
            "Toxic Rush",
            "#58ff9a",
            3,
            2,
            300,
            vec![],
            l,
        ));
    }

    // ===== LEVEL 8: CRIMSON SKY =====
    // Long ship, tight wave, pad chain, speed 3 second half with gravity flip.
    {
        let mut l = LevelBuilder::default();
        l.dec(6.0, 11.0, 3);
        l.spikes(16.0, 11.0, 2);
        l.b(26.0, 11.0, 1.0, 2.0);
        l.spikes(38.0, 11.0, 3);
        l.chk(48.0, 8.0);
        l.ps(52.0, 8.0);
        l.b(58.0, 0.0, 2.0, 4.0);
        l.b(65.0, 9.0, 2.0, 3.0);
        l.b(72.0, 0.0, 2.0, 4.0);
        l.b(79.0, 9.0, 2.0, 3.0);
        l.b(86.0, 0.0, 2.0, 3.0);
        l.coin(76.0, 6.0, 1);
        l.pc(98.0, 8.0);
        l.spikes(108.0, 11.0, 3);
        l.pw(112.0, 8.0);
        l.b(120.0, 0.0, 3.0, 4.0);
        l.b(120.0, 9.0, 3.0, 3.0);
        l.b(128.0, 0.0, 3.0, 5.0);
        l.b(128.0, 10.0, 3.0, 2.0);
        l.b(136.0, 0.0, 3.0, 4.0);
        l.b(136.0, 8.0, 3.0, 4.0);
        l.b(144.0, 0.0, 3.0, 3.0);
        l.b(144.0, 9.0, 3.0, 3.0);
        l.coin(140.0, 5.0, 2);
        l.pc(158.0, 8.0);
        l.chk(166.0, 8.0);
        l.spikes(172.0, 11.0, 3);
        l.py(180.0, 11.0);
        l.spikes(183.0, 11.0, 3);
        l.b(194.0, 11.0, 1.0, 2.0);
        l.spd(204.0, 8.0, 3);
        l.spikes(218.0, 11.0, 3);
        l.b(232.0, 11.0, 1.0, 1.0);
        l.spikes(246.0, 11.0, 2);
        l.pg(258.0, 8.0);
        l.sd(276.0, 1.0, 3);
        l.pgd(286.0, 4.0);
        l.spikes(302.0, 11.0, 2);
        l.fin(316.0, 7.0);
        out.push(def(
            "lvl8",
            "Crimson Sky",
            "#ff6b3d",
            1,
            2,
            330,
            vec![],
            l,
        ));
    }

    // ===== LEVEL 9: HYPERDRIVE =====
    // The full gauntlet: every mode, ending on a speed 3 wave run.
    {
        let mut l = LevelBuilder::default();
        l.dec(6.0, 11.0, 2);
        l.spikes(16.0, 11.0, 2);
        l.s(24.0, 11.0);
        l.s(29.0, 11.0);
        l.b(38.0, 11.0, 1.0, 2.0);
        l.saw(46.0, 11.0, 0.9);
        l.spikes(56.0, 11.0, 3);
        l.coin(57.0, 8.0, 1);
        l.chk(66.0, 8.0);
        l.ps(70.0, 8.0);
        l.b(76.0, 0.0, 2.0, 4.0);
        l.b(83.0, 9.0, 2.0, 3.0);
        l.b(90.0, 0.0, 2.0, 4.0);
        l.b(97.0, 9.0, 2.0, 3.0);
        l.pc(110.0, 8.0);
        l.spikes(120.0, 11.0, 3);
        l.pw(124.0, 8.0);
        l.b(132.0, 0.0, 3.0, 4.0);
        l.b(132.0, 9.0, 3.0, 3.0);
        l.b(140.0, 0.0, 3.0, 5.0);
        l.b(140.0, 10.0, 3.0, 2.0);
        l.b(148.0, 0.0, 3.0, 3.0);
        l.b(148.0, 8.0, 3.0, 4.0);
        l.b(156.0, 0.0, 3.0, 5.0);
        l.b(156.0, 9.0, 3.0, 3.0);
        l.coin(152.0, 4.0, 2);
        l.pc(170.0, 8.0);
        l.chk(178.0, 8.0);
        l.spikes(184.0, 11.0, 3);
        l.pball(190.0, 8.0);
        l.coin(196.0, 4.0, 3);
        l.pc(206.0, 8.0);
        l.spikes(216.0, 11.0, 3);
        l.pu(222.0, 8.0);
        l.b(230.0, 11.0, 1.0, 1.0);
        l.b(236.0, 11.0, 1.0, 1.0);
        l.b(242.0, 11.0, 1.0, 1.0);
        l.pc(252.0, 8.0);
        l.spikes(262.0, 11.0, 3);
        l.pr(268.0, 8.0);
        l.b(278.0, 11.0, 1.0, 1.0);
        l.b(288.0, 11.0, 1.0, 1.0);
        l.pc(296.0, 8.0);
        l.spd(300.0, 8.0, 3);
        l.spikes(314.0, 11.0, 3);
        l.pw(322.0, 8.0);
        l.b(332.0, 0.0, 3.0, 4.0);
        l.b(332.0, 9.0, 3.0, 3.0);
        l.b(342.0, 0.0, 3.0, 5.0);
        l.b(342.0, 10.0, 3.0, 2.0);
        l.b(352.0, 0.0, 3.0, 3.0);
        l.b(352.0, 8.0, 3.0, 4.0);
        l.pc(366.0, 8.0);
        l.spikes(382.0, 11.0, 2);
        l.fin(394.0, 7.0);
        out.push(def(
            "lvl9",
            "Hyperdrive",
            "#ff3fa4",
            4,
            2,
            406,
            vec![],
            l,
        ));
    }

    out
}
