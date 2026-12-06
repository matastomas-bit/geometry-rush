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

pub fn levels() -> Vec<LevelDef> {
    let mut out = Vec::new();

    // ===== LEVEL 1: STARTER DASH =====
    {
        let mut l = LevelBuilder::default();
        l.dec(5.0, 11.0, 1)
            .dec(14.0, 11.0, 2)
            .dec(62.0, 11.0, 1)
            .dec(110.0, 11.0, 2);
        l.spikes(20.0, 11.0, 2);
        l.b(26.0, 11.0, 1.0, 1.0);
        l.spikes(32.0, 11.0, 3);
        l.coin(33.0, 8.0, 1);
        l.spikes(38.0, 11.0, 3);
        l.py(46.0, 11.0);
        l.spikes(49.0, 11.0, 3);
        l.coin(50.0, 7.0, 2);
        l.spikes(58.0, 11.0, 3);
        l.chk(66.0, 8.0);
        l.pball(70.0, 8.0);
        l.coin(78.0, 5.0, 3);
        l.pc(88.0, 8.0);
        l.spikes(98.0, 11.0, 3);
        l.spikes(105.0, 11.0, 2);
        l.fin(114.0, 7.0);
        out.push(def(
            "lvl1",
            "Starter Dash",
            "#38e8ff",
            0,
            1,
            128,
            vec![(10, 2)],
            l,
        ));
    }

    // ===== LEVEL 2: ROCKET RUN =====
    {
        let mut l = LevelBuilder::default();
        l.spikes(14.0, 11.0, 2);
        l.b(20.0, 11.0, 1.0, 2.0);
        l.spikes(27.0, 11.0, 3);
        l.chk(33.0, 8.0);
        l.ps(38.0, 8.0);
        for x in (46..80).step_by(4) {
            l.b(x as f32, 3.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.saw(54.0, 7.0, 1.1);
        l.coin(59.0, 7.0, 1);
        l.saw(66.0, 6.0, 1.1);
        l.saw(74.0, 7.0, 1.0);
        l.chk(82.0, 8.0);
        l.pc(86.0, 8.0);
        l.spikes(96.0, 11.0, 3);
        l.coin(98.0, 8.0, 2);
        l.spikes(106.0, 11.0, 3);
        l.ps(112.0, 8.0);
        for x in (120..153).step_by(3) {
            l.b(x as f32, 2.0, 1.0, 1.0);
            l.b(x as f32, 11.0, 1.0, 1.0);
        }
        l.saw(130.0, 5.0, 0.9);
        l.saw(140.0, 8.0, 0.9);
        l.coin(145.0, 6.0, 3);
        l.pc(158.0, 8.0);
        l.spikes(168.0, 11.0, 2);
        l.fin(176.0, 7.0);
        out.push(def(
            "lvl2",
            "Rocket Run",
            "#ff6b3d",
            1,
            1,
            190,
            vec![(8, 2)],
            l,
        ));
    }

    // ===== LEVEL 3: GRAVITY FLIP =====
    {
        let mut l = LevelBuilder::default();
        l.spikes(14.0, 11.0, 2);
        l.b(20.0, 11.0, 1.0, 2.0);
        l.chk(26.0, 8.0);
        l.pg(30.0, 8.0);
        l.sd(42.0, 1.0, 3);
        l.coin(46.0, 4.0, 1);
        l.sd(54.0, 1.0, 3);
        l.pgd(62.0, 4.0);
        l.chk(72.0, 8.0);
        l.spikes(76.0, 11.0, 2);
        l.pu(82.0, 8.0);
        for x in (90..111).step_by(5) {
            l.b(x as f32, 3.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.saw(96.0, 7.0, 1.0);
        l.coin(101.0, 7.0, 2);
        l.saw(106.0, 6.0, 1.0);
        l.pc(114.0, 8.0);
        l.spikes(124.0, 11.0, 3);
        l.py(130.0, 11.0);
        l.spikes(133.0, 11.0, 3);
        l.chk(140.0, 8.0);
        l.pball(144.0, 8.0);
        l.coin(152.0, 5.0, 3);
        l.pc(160.0, 8.0);
        l.spikes(174.0, 11.0, 2);
        l.fin(182.0, 7.0);
        out.push(def(
            "lvl3",
            "Gravity Flip",
            "#a06bff",
            2,
            2,
            196,
            vec![(9, 2)],
            l,
        ));
    }

    // ===== LEVEL 4: WAVE TRIAL =====
    {
        let mut l = LevelBuilder::default();
        l.spikes(14.0, 11.0, 2);
        l.chk(20.0, 8.0);
        l.pw(24.0, 8.0);
        for x in (30..70).step_by(2) {
            l.b(x as f32, 2.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.b(36.0, 2.0, 2.0, 2.0);
        l.b(44.0, 9.0, 2.0, 3.0);
        l.b(52.0, 2.0, 2.0, 3.0);
        l.b(60.0, 8.0, 2.0, 4.0);
        l.coin(40.0, 6.0, 1);
        l.coin(48.0, 6.0, 2);
        l.chk(72.0, 8.0);
        l.pc(74.0, 8.0);
        l.spikes(84.0, 11.0, 4);
        l.psp(90.0, 8.0);
        l.spikes(96.0, 11.0, 3);
        l.coin(97.0, 5.0, 3);
        l.pc(104.0, 8.0);
        l.py(114.0, 11.0);
        l.spikes(117.0, 11.0, 3);
        l.pw(124.0, 8.0);
        for x in (130..160).step_by(2) {
            l.b(x as f32, 2.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.b(136.0, 8.0, 2.0, 3.0);
        l.b(144.0, 2.0, 2.0, 4.0);
        l.b(152.0, 8.0, 2.0, 2.0);
        l.pc(164.0, 8.0);
        l.spikes(176.0, 11.0, 2);
        l.fin(184.0, 7.0);
        out.push(def(
            "lvl4",
            "Wave Trial",
            "#58ff9a",
            3,
            2,
            198,
            vec![(9, 2)],
            l,
        ));
    }

    // ===== LEVEL 5: FINAL CHAOS =====
    {
        let mut l = LevelBuilder::default();
        l.spikes(14.0, 11.0, 2);
        l.b(20.0, 11.0, 1.0, 2.0);
        l.spikes(26.0, 11.0, 3);
        l.chk(32.0, 8.0);
        l.spd(36.0, 8.0, 2);
        l.spikes(44.0, 11.0, 3);
        l.ps(50.0, 8.0);
        for x in (58..87).step_by(3) {
            l.b(x as f32, 2.0, 1.0, 1.0);
            l.b(x as f32, 11.0, 1.0, 1.0);
        }
        l.saw(66.0, 6.0, 1.0);
        l.coin(72.0, 7.0, 1);
        l.saw(78.0, 8.0, 1.0);
        l.pc(92.0, 8.0);
        l.spikes(102.0, 11.0, 3);
        l.pg(108.0, 8.0);
        l.sd(120.0, 1.0, 3);
        l.coin(124.0, 4.0, 2);
        l.pgd(132.0, 4.0);
        l.chk(142.0, 8.0);
        l.spikes(146.0, 11.0, 2);
        l.pball(150.0, 8.0);
        l.coin(158.0, 5.0, 3);
        l.pc(166.0, 8.0);
        l.spikes(178.0, 11.0, 3);
        l.pu(184.0, 8.0);
        for x in (192..211).step_by(5) {
            l.b(x as f32, 3.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.pc(216.0, 8.0);
        l.spikes(224.0, 11.0, 2);
        l.spd(228.0, 8.0, 3);
        l.fin(238.0, 7.0);
        out.push(def(
            "lvl5",
            "Final Chaos",
            "#ff3fa4",
            4,
            1,
            252,
            vec![(8, 2)],
            l,
        ));
    }

    // ===== LEVEL 6: NEON CIRCUIT =====
    {
        let mut l = LevelBuilder::default();
        l.dec(5.0, 11.0, 1)
            .dec(13.0, 11.0, 2)
            .dec(96.0, 11.0, 1)
            .dec(176.0, 11.0, 2);
        l.spikes(14.0, 11.0, 2);
        l.b(20.0, 11.0, 1.0, 1.0);
        l.spikes(26.0, 11.0, 3);
        l.coin(28.0, 8.0, 1);
        l.chk(34.0, 8.0);
        l.ps(38.0, 8.0);
        for x in (44..76).step_by(4) {
            l.b(x as f32, 2.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.saw(56.0, 7.0, 1.0);
        l.coin(62.0, 5.0, 2);
        l.pc(84.0, 8.0);
        l.spikes(92.0, 11.0, 3);
        l.py(96.0, 11.0);
        l.spikes(99.0, 11.0, 3);
        l.chk(108.0, 8.0);
        l.pball(112.0, 8.0);
        l.coin(122.0, 5.0, 3);
        l.pc(132.0, 8.0);
        l.spikes(140.0, 11.0, 3);
        l.pu(146.0, 8.0);
        for x in (154..184).step_by(5) {
            l.b(x as f32, 3.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.saw(164.0, 7.0, 1.0);
        l.pc(190.0, 8.0);
        l.chk(198.0, 8.0);
        l.spikes(204.0, 11.0, 2);
        l.spd(208.0, 8.0, 2);
        l.spikes(216.0, 11.0, 3);
        l.fin(228.0, 7.0);
        out.push(def(
            "lvl6",
            "Neon Circuit",
            "#38e8ff",
            0,
            2,
            242,
            vec![(10, 2)],
            l,
        ));
    }

    // ===== LEVEL 7: TOXIC RUSH =====
    {
        let mut l = LevelBuilder::default();
        l.dec(5.0, 11.0, 1)
            .dec(13.0, 11.0, 2)
            .dec(110.0, 11.0, 1)
            .dec(190.0, 11.0, 2);
        l.spikes(14.0, 11.0, 2);
        l.b(20.0, 11.0, 1.0, 1.0);
        l.spikes(26.0, 11.0, 3);
        l.chk(32.0, 8.0);
        l.pr(36.0, 8.0);
        l.spikes(44.0, 11.0, 2);
        l.spikes(50.0, 11.0, 3);
        l.coin(52.0, 8.0, 1);
        l.pc(56.0, 8.0);
        l.spikes(64.0, 11.0, 3);
        l.psp(70.0, 8.0);
        l.b(78.0, 11.0, 1.0, 1.0);
        l.coin(80.0, 5.0, 2);
        l.pc(88.0, 8.0);
        l.spikes(96.0, 11.0, 3);
        l.chk(102.0, 8.0);
        l.pball(106.0, 8.0);
        l.pc(122.0, 8.0);
        l.spikes(130.0, 11.0, 3);
        l.pw(136.0, 8.0);
        for x in (144..174).step_by(2) {
            l.b(x as f32, 2.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.b(150.0, 8.0, 2.0, 2.0);
        l.b(162.0, 2.0, 2.0, 3.0);
        l.coin(156.0, 5.0, 3);
        l.pc(180.0, 8.0);
        l.spikes(188.0, 11.0, 3);
        l.spd(192.0, 8.0, 3);
        l.spikes(202.0, 11.0, 2);
        l.chk(208.0, 8.0);
        l.spikes(214.0, 11.0, 3);
        l.fin(228.0, 7.0);
        out.push(def(
            "lvl7",
            "Toxic Rush",
            "#58ff9a",
            3,
            2,
            242,
            vec![(10, 2)],
            l,
        ));
    }

    // ===== LEVEL 8: CRIMSON SKY =====
    {
        let mut l = LevelBuilder::default();
        l.dec(5.0, 11.0, 3)
            .dec(13.0, 11.0, 1)
            .dec(90.0, 11.0, 2)
            .dec(200.0, 11.0, 1);
        l.spikes(14.0, 11.0, 2);
        l.b(20.0, 11.0, 1.0, 1.0);
        l.spikes(26.0, 11.0, 3);
        l.coin(28.0, 8.0, 1);
        l.chk(34.0, 8.0);
        l.ps(38.0, 8.0);
        for x in (44..76).step_by(4) {
            l.b(x as f32, 2.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.saw(58.0, 7.0, 1.1);
        l.coin(64.0, 6.0, 2);
        l.pc(82.0, 8.0);
        l.spikes(90.0, 11.0, 3);
        l.py(94.0, 11.0);
        l.spikes(97.0, 11.0, 3);
        l.chk(104.0, 8.0);
        l.pg(108.0, 8.0);
        l.sd(116.0, 1.0, 3);
        l.coin(120.0, 2.0, 3);
        l.pgd(126.0, 4.0);
        l.chk(134.0, 8.0);
        l.pball(138.0, 8.0);
        l.pc(154.0, 8.0);
        l.spikes(162.0, 11.0, 3);
        l.pu(168.0, 8.0);
        for x in (176..205).step_by(5) {
            l.b(x as f32, 3.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.saw(186.0, 7.0, 1.0);
        l.pc(212.0, 8.0);
        l.spikes(220.0, 11.0, 3);
        l.spd(224.0, 8.0, 3);
        l.spikes(234.0, 11.0, 2);
        l.fin(248.0, 7.0);
        out.push(def(
            "lvl8",
            "Crimson Sky",
            "#ff6b3d",
            1,
            2,
            262,
            vec![(10, 2), (206, 2)],
            l,
        ));
    }

    // ===== LEVEL 9: HYPERDRIVE =====
    {
        let mut l = LevelBuilder::default();
        l.dec(5.0, 11.0, 2)
            .dec(13.0, 11.0, 1)
            .dec(100.0, 11.0, 3)
            .dec(220.0, 11.0, 2);
        l.spikes(14.0, 11.0, 2);
        l.b(20.0, 11.0, 1.0, 1.0);
        l.spikes(26.0, 11.0, 3);
        l.coin(28.0, 8.0, 1);
        l.chk(34.0, 8.0);
        l.ps(38.0, 8.0);
        for x in (44..76).step_by(4) {
            l.b(x as f32, 2.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.saw(56.0, 7.0, 1.1);
        l.saw(68.0, 7.0, 1.1);
        l.coin(62.0, 6.0, 2);
        l.pc(84.0, 8.0);
        l.spikes(92.0, 11.0, 3);
        l.py(96.0, 11.0);
        l.spikes(99.0, 11.0, 3);
        l.chk(106.0, 8.0);
        l.pw(110.0, 8.0);
        for x in (118..152).step_by(2) {
            l.b(x as f32, 2.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.b(126.0, 8.0, 2.0, 2.0);
        l.b(140.0, 2.0, 2.0, 3.0);
        l.coin(134.0, 5.0, 3);
        l.pc(158.0, 8.0);
        l.spikes(166.0, 11.0, 3);
        l.pball(172.0, 8.0);
        l.pc(188.0, 8.0);
        l.spikes(196.0, 11.0, 3);
        l.pu(202.0, 8.0);
        for x in (210..246).step_by(4) {
            l.b(x as f32, 3.0, 2.0, 1.0);
            l.b(x as f32, 11.0, 2.0, 1.0);
        }
        l.saw(224.0, 7.0, 1.1);
        l.saw(236.0, 7.0, 1.1);
        l.pc(252.0, 8.0);
        l.spd(258.0, 8.0, 4);
        l.spikes(266.0, 11.0, 2);
        l.chk(272.0, 8.0);
        l.spikes(278.0, 11.0, 3);
        l.fin(292.0, 7.0);
        out.push(def(
            "lvl9",
            "Hyperdrive",
            "#ff3fa4",
            4,
            3,
            306,
            vec![(10, 2), (250, 2)],
            l,
        ));
    }

    out
}
