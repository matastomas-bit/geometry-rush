//! Procedurally generated audio. All sounds are synthesized at startup and
//! packed as in-memory WAV files, so the game needs no external assets.
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};

const SR: u32 = 44_100;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Sfx {
    Jump = 0,
    Orb,
    Coin,
    Pad,
    Check,
    Portal,
    Death,
    Win,
    Click,
}
pub const SFX_COUNT: usize = 9;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum MusicKind {
    Menu = 0,
    Neon = 1,
    Inferno = 2,
    Void = 3,
    Toxic = 4,
    Rose = 5,
}
const MUSIC_COUNT: usize = 6;

impl MusicKind {
    /// Each stage theme gets its own original loop.
    pub fn for_theme(theme: usize) -> Self {
        match theme % 5 {
            0 => MusicKind::Neon,
            1 => MusicKind::Inferno,
            2 => MusicKind::Void,
            3 => MusicKind::Toxic,
            _ => MusicKind::Rose,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            MusicKind::Menu => "NEON DREAMS",
            MusicKind::Neon => "CIRCUIT PULSE",
            MusicKind::Inferno => "INFERNO DRIVE",
            MusicKind::Void => "VOID SIGNAL",
            MusicKind::Toxic => "TOXIC GROOVE",
            MusicKind::Rose => "CRIMSON HEART",
        }
    }
}

pub struct Audio {
    sfx: Vec<Option<Sound>>,
    music: Vec<Option<Sound>>,
    current: Option<MusicKind>,
    pub music_volume: f32,
    pub sfx_volume: f32,
}

impl Audio {
    pub async fn new(music_volume: f32, sfx_volume: f32) -> Self {
        let mut out = Self {
            sfx: (0..SFX_COUNT).map(|_| None).collect(),
            music: (0..MUSIC_COUNT).map(|_| None).collect(),
            current: None,
            music_volume,
            sfx_volume,
        };

        for i in 0..SFX_COUNT {
            let samples = make_sfx(match i {
                0 => Sfx::Jump,
                1 => Sfx::Orb,
                2 => Sfx::Coin,
                3 => Sfx::Pad,
                4 => Sfx::Check,
                5 => Sfx::Portal,
                6 => Sfx::Death,
                7 => Sfx::Win,
                _ => Sfx::Click,
            });
            if let Ok(sound) = load_sound_from_bytes(&wav_bytes(&samples)).await {
                out.sfx[i] = Some(sound);
            }
        }

        for i in 0..MUSIC_COUNT {
            let kind = match i {
                0 => MusicKind::Menu,
                1 => MusicKind::Neon,
                2 => MusicKind::Inferno,
                3 => MusicKind::Void,
                4 => MusicKind::Toxic,
                _ => MusicKind::Rose,
            };
            let samples = make_music(kind);
            if let Ok(sound) = load_sound_from_bytes(&wav_bytes(&samples)).await {
                out.music[i] = Some(sound);
            }
        }

        out
    }

    pub fn play_sfx(&self, sfx: Sfx) {
        if let Some(sound) = &self.sfx[sfx as usize] {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: self.sfx_volume,
                },
            );
        }
    }

    pub fn play_music(&mut self, kind: MusicKind) {
        if self.current == Some(kind) {
            return;
        }
        self.stop_music();
        if let Some(sound) = &self.music[kind as usize] {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: true,
                    volume: self.music_volume,
                },
            );
            self.current = Some(kind);
        }
    }

    pub fn stop_music(&mut self) {
        if let Some(kind) = self.current.take() {
            if let Some(sound) = &self.music[kind as usize] {
                stop_sound(sound);
            }
        }
    }

    pub fn set_music_volume(&mut self, v: f32) {
        self.music_volume = v.clamp(0.0, 1.0);
        if let Some(kind) = self.current {
            if let Some(sound) = &self.music[kind as usize] {
                set_sound_volume(sound, self.music_volume);
            }
        }
    }
}

/* ===================== WAV ===================== */

fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&SR.to_le_bytes());
    out.extend_from_slice(&(SR * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/* ===================== SYNTH ===================== */

fn wave_sample(wave: u8, phase: f32) -> f32 {
    let frac = phase - phase.floor();
    match wave {
        0 => (frac * std::f32::consts::TAU).sin(),
        1 => {
            if frac < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        2 => 2.0 * frac - 1.0,
        _ => 4.0 * (frac - 0.5).abs() - 1.0,
    }
}

#[allow(clippy::too_many_arguments)]
fn add_tone(
    buf: &mut [f32],
    start: f32,
    dur: f32,
    f0: f32,
    f1: f32,
    wave: u8,
    vol: f32,
    attack: f32,
) {
    let start_i = (start * SR as f32) as usize;
    let n = (dur * SR as f32) as usize;
    let mut phase = 0.0f32;
    for i in 0..n {
        let idx = start_i + i;
        if idx >= buf.len() {
            break;
        }
        let t = i as f32 / SR as f32;
        let u = (t / dur).clamp(0.0, 1.0);
        let f = f0 + (f1 - f0) * u;
        phase += f / SR as f32;
        let env = if t < attack {
            t / attack.max(0.0001)
        } else {
            (-4.0 * (t - attack) / dur).exp()
        };
        buf[idx] += wave_sample(wave, phase) * vol * env;
    }
}

struct Noise(u32);
impl Noise {
    fn new(seed: u32) -> Self {
        Noise(if seed == 0 { 1 } else { seed })
    }
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0 as f32 / 2147483648.0 - 1.0
    }
}

fn add_noise(buf: &mut [f32], start: f32, dur: f32, vol: f32, decay: f32, seed: u32) {
    let start_i = (start * SR as f32) as usize;
    let n = (dur * SR as f32) as usize;
    let mut noise = Noise::new(seed);
    for i in 0..n {
        let idx = start_i + i;
        if idx >= buf.len() {
            break;
        }
        let t = i as f32 / SR as f32;
        buf[idx] += noise.next() * vol * (-t * decay).exp();
    }
}

fn add_kick(buf: &mut [f32], start: f32, vol: f32) {
    let start_i = (start * SR as f32) as usize;
    let n = (0.22 * SR as f32) as usize;
    let mut phase = 0.0f32;
    for i in 0..n {
        let idx = start_i + i;
        if idx >= buf.len() {
            break;
        }
        let t = i as f32 / SR as f32;
        let f = 48.0 + 120.0 * (-t * 26.0).exp();
        phase += f / SR as f32;
        let env = (-t * 13.0).exp();
        buf[idx] += (phase * std::f32::consts::TAU).sin() * vol * env;
    }
}

fn normalize(buf: &mut [f32], target: f32) {
    let peak = buf.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if peak > 0.0001 {
        let g = target / peak;
        for v in buf.iter_mut() {
            *v *= g;
        }
    }
}

fn midi(n: i32) -> f32 {
    440.0 * 2f32.powf((n as f32 - 69.0) / 12.0)
}

fn make_sfx(kind: Sfx) -> Vec<f32> {
    let dur = match kind {
        Sfx::Jump => 0.14,
        Sfx::Orb => 0.22,
        Sfx::Coin => 0.3,
        Sfx::Pad => 0.26,
        Sfx::Check => 0.42,
        Sfx::Portal => 0.4,
        Sfx::Death => 0.6,
        Sfx::Win => 1.0,
        Sfx::Click => 0.06,
    };
    let mut b = vec![0.0f32; (dur * SR as f32) as usize + 8];
    match kind {
        Sfx::Jump => {
            add_tone(&mut b, 0.0, 0.12, 420.0, 760.0, 1, 0.42, 0.004);
            add_tone(&mut b, 0.0, 0.09, 840.0, 1200.0, 0, 0.16, 0.004);
        }
        Sfx::Orb => {
            add_tone(&mut b, 0.0, 0.2, 520.0, 1100.0, 3, 0.45, 0.005);
            add_tone(&mut b, 0.02, 0.16, 1040.0, 1660.0, 0, 0.2, 0.005);
        }
        Sfx::Coin => {
            add_tone(&mut b, 0.0, 0.08, 988.0, 988.0, 3, 0.42, 0.003);
            add_tone(&mut b, 0.075, 0.2, 1319.0, 1319.0, 3, 0.44, 0.003);
        }
        Sfx::Pad => {
            add_tone(&mut b, 0.0, 0.22, 220.0, 920.0, 3, 0.5, 0.008);
            add_noise(&mut b, 0.0, 0.12, 0.12, 30.0, 77);
        }
        Sfx::Check => {
            for (i, n) in [660.0, 880.0, 1320.0].iter().enumerate() {
                add_tone(
                    &mut b,
                    i as f32 * 0.09,
                    0.16,
                    *n,
                    *n,
                    3,
                    0.35,
                    0.004,
                );
            }
        }
        Sfx::Portal => {
            add_tone(&mut b, 0.0, 0.36, 170.0, 1500.0, 2, 0.3, 0.01);
            add_tone(&mut b, 0.06, 0.3, 900.0, 300.0, 0, 0.16, 0.01);
        }
        Sfx::Death => {
            add_tone(&mut b, 0.0, 0.55, 330.0, 55.0, 1, 0.34, 0.004);
            add_tone(&mut b, 0.0, 0.45, 200.0, 40.0, 2, 0.24, 0.004);
            add_noise(&mut b, 0.0, 0.35, 0.28, 9.0, 1234);
        }
        Sfx::Win => {
            for (i, n) in [523.25, 659.25, 783.99, 1046.5].iter().enumerate() {
                add_tone(
                    &mut b,
                    i as f32 * 0.14,
                    0.32,
                    *n,
                    *n,
                    3,
                    0.35,
                    0.008,
                );
            }
            add_tone(&mut b, 0.56, 0.4, 1046.5, 1046.5, 0, 0.2, 0.01);
        }
        Sfx::Click => {
            add_tone(&mut b, 0.0, 0.045, 900.0, 900.0, 1, 0.3, 0.001);
        }
    }
    normalize(&mut b, 0.82);
    b
}

struct MusicCfg {
    bpm: f32,
    bars: usize,
    drums: bool,
    kick: bool,
    snare: bool,
    hats: f32,
    pad_vol: f32,
    arp_vol: f32,
    bass_vol: f32,
    lead_vol: f32,
    pad_wave: u8,
    arp_wave: u8,
    bass_wave: u8,
    lead_wave: u8,
    arp_step: usize,
    arp_octave: i32,
    bass_octave: i32,
    swing: f32,
    arp_pat: &'static [usize],
    lead_pat: &'static [(usize, i32)],
    chords: &'static [[i32; 3]; 4],
}

// Chord progressions (MIDI note numbers, root position triads).
const PROG_AM: [[i32; 3]; 4] = [[57, 60, 64], [53, 57, 60], [48, 52, 55], [55, 59, 62]];
const PROG_DM: [[i32; 3]; 4] = [[50, 53, 57], [46, 50, 53], [41, 45, 48], [48, 52, 55]];
const PROG_CM: [[i32; 3]; 4] = [[48, 51, 55], [44, 48, 51], [39, 43, 46], [46, 50, 53]];
const PROG_EM: [[i32; 3]; 4] = [[52, 55, 59], [48, 52, 55], [43, 47, 50], [50, 54, 57]];
const PROG_FSM: [[i32; 3]; 4] = [[54, 57, 61], [50, 54, 57], [45, 49, 52], [52, 56, 59]];

// Sixteenth-note arpeggio shapes (indexes wrap around the triad).
const ARP_A: [usize; 16] = [0, 1, 2, 1, 0, 2, 1, 2, 0, 1, 2, 3, 2, 1, 0, 1];
const ARP_B: [usize; 16] = [0, 2, 1, 3, 0, 1, 2, 1, 3, 2, 1, 0, 2, 3, 1, 2];
const ARP_C: [usize; 16] = [0, 1, 0, 2, 1, 2, 0, 1, 2, 0, 2, 1, 0, 2, 1, 0];
const ARP_D: [usize; 8] = [0, 1, 2, 3, 2, 1, 0, 2];

// Little lead motifs: (chord tone index, octave offset), eight per bar.
const LEAD_A: [(usize, i32); 8] = [
    (0, 12), (2, 12), (1, 12), (2, 12), (0, 24), (1, 12), (2, 24), (1, 12),
];
const LEAD_B: [(usize, i32); 8] = [
    (2, 12), (1, 12), (0, 12), (1, 24), (2, 12), (0, 24), (1, 12), (2, 12),
];
const LEAD_C: [(usize, i32); 8] = [
    (0, 24), (0, 12), (2, 12), (1, 24), (2, 12), (1, 12), (0, 24), (2, 24),
];
const LEAD_D: [(usize, i32); 4] = [(0, 12), (1, 12), (2, 24), (1, 12)];

fn music_cfg(kind: MusicKind) -> MusicCfg {
    match kind {
        MusicKind::Menu => MusicCfg {
            bpm: 88.0,
            bars: 8,
            drums: false,
            kick: false,
            snare: false,
            hats: 0.0,
            pad_vol: 0.17,
            arp_vol: 0.10,
            bass_vol: 0.11,
            lead_vol: 0.07,
            pad_wave: 3,
            arp_wave: 3,
            bass_wave: 0,
            lead_wave: 0,
            arp_step: 2,
            arp_octave: 12,
            bass_octave: -12,
            swing: 0.04,
            arp_pat: &ARP_C,
            lead_pat: &LEAD_D,
            chords: &PROG_AM,
        },
        MusicKind::Neon => MusicCfg {
            bpm: 126.0,
            bars: 8,
            drums: true,
            kick: true,
            snare: true,
            hats: 0.07,
            pad_vol: 0.08,
            arp_vol: 0.14,
            bass_vol: 0.19,
            lead_vol: 0.08,
            pad_wave: 3,
            arp_wave: 1,
            bass_wave: 2,
            lead_wave: 3,
            arp_step: 1,
            arp_octave: 12,
            bass_octave: -12,
            swing: 0.0,
            arp_pat: &ARP_A,
            lead_pat: &LEAD_A,
            chords: &PROG_AM,
        },
        MusicKind::Inferno => MusicCfg {
            bpm: 142.0,
            bars: 8,
            drums: true,
            kick: true,
            snare: true,
            hats: 0.09,
            pad_vol: 0.07,
            arp_vol: 0.12,
            bass_vol: 0.20,
            lead_vol: 0.09,
            pad_wave: 2,
            arp_wave: 1,
            bass_wave: 2,
            lead_wave: 1,
            arp_step: 1,
            arp_octave: 12,
            bass_octave: -12,
            swing: 0.06,
            arp_pat: &ARP_B,
            lead_pat: &LEAD_B,
            chords: &PROG_DM,
        },
        MusicKind::Void => MusicCfg {
            bpm: 112.0,
            bars: 8,
            drums: true,
            kick: true,
            snare: false,
            hats: 0.03,
            pad_vol: 0.13,
            arp_vol: 0.09,
            bass_vol: 0.16,
            lead_vol: 0.09,
            pad_wave: 3,
            arp_wave: 0,
            bass_wave: 0,
            lead_wave: 3,
            arp_step: 2,
            arp_octave: 24,
            bass_octave: -12,
            swing: 0.10,
            arp_pat: &ARP_C,
            lead_pat: &LEAD_C,
            chords: &PROG_CM,
        },
        MusicKind::Toxic => MusicCfg {
            bpm: 152.0,
            bars: 8,
            drums: true,
            kick: true,
            snare: true,
            hats: 0.12,
            pad_vol: 0.06,
            arp_vol: 0.14,
            bass_vol: 0.21,
            lead_vol: 0.08,
            pad_wave: 1,
            arp_wave: 1,
            bass_wave: 2,
            lead_wave: 3,
            arp_step: 1,
            arp_octave: 12,
            bass_octave: -12,
            swing: 0.0,
            arp_pat: &ARP_D,
            lead_pat: &LEAD_A,
            chords: &PROG_EM,
        },
        MusicKind::Rose => MusicCfg {
            bpm: 164.0,
            bars: 8,
            drums: true,
            kick: true,
            snare: true,
            hats: 0.15,
            pad_vol: 0.05,
            arp_vol: 0.15,
            bass_vol: 0.23,
            lead_vol: 0.09,
            pad_wave: 1,
            arp_wave: 0,
            bass_wave: 2,
            lead_wave: 1,
            arp_step: 1,
            arp_octave: 12,
            bass_octave: -12,
            swing: 0.03,
            arp_pat: &ARP_B,
            lead_pat: &LEAD_B,
            chords: &PROG_FSM,
        },
    }
}

fn make_music(kind: MusicKind) -> Vec<f32> {
    let c = music_cfg(kind);
    let beat = 60.0 / c.bpm;
    let step = beat / 4.0;
    let total = c.bars as f32 * 4.0 * beat;
    let mut b = vec![0.0f32; (total * SR as f32) as usize + 16];

    for bar in 0..c.bars {
        let chord = c.chords[bar % 4];
        let bar_start = bar as f32 * 4.0 * beat;

        // Warm pad.
        for &n in &chord {
            add_tone(
                &mut b,
                bar_start + 0.01,
                4.0 * beat * 0.96,
                midi(n),
                midi(n),
                c.pad_wave,
                c.pad_vol,
                0.12,
            );
        }

        // Lead motif.
        if c.lead_vol > 0.0 {
            for (k, &(idx, octave)) in c.lead_pat.iter().enumerate() {
                let n = chord[idx % chord.len()] + octave;
                let t = bar_start + k as f32 * beat * 0.5;
                add_tone(
                    &mut b,
                    t,
                    beat * 0.46,
                    midi(n),
                    midi(n),
                    c.lead_wave,
                    c.lead_vol,
                    0.006,
                );
            }
        }

        // Bass pulse.
        for beat_i in [0usize, 2] {
            let t = bar_start + beat_i as f32 * beat;
            add_tone(
                &mut b,
                t,
                beat * 1.4,
                midi(chord[0] + c.bass_octave),
                midi(chord[0] + c.bass_octave),
                c.bass_wave,
                c.bass_vol,
                0.006,
            );
        }

        // Arpeggio: sixteenths or eighths depending on the track.
        let mut s = 0usize;
        while s < 16 {
            let idx = c.arp_pat[s % c.arp_pat.len()] % chord.len();
            let octave = c.arp_octave + 12 * ((s / 8) % 2) as i32;
            let n = chord[idx] + octave;
            let swing = if s % 2 == 1 { c.swing * step } else { 0.0 };
            let t = bar_start + s as f32 * step + swing;
            add_tone(
                &mut b,
                t,
                step * 0.85,
                midi(n),
                midi(n),
                c.arp_wave,
                c.arp_vol,
                0.003,
            );
            s += c.arp_step.max(1);
        }

        if c.drums {
            if c.kick {
                for beat_i in [0usize, 2] {
                    add_kick(&mut b, bar_start + beat_i as f32 * beat, 0.5);
                }
            }
            if c.snare {
                for beat_i in [1usize, 3] {
                    add_noise(
                        &mut b,
                        bar_start + beat_i as f32 * beat,
                        0.13,
                        0.22,
                        22.0,
                        700 + bar as u32 * 13 + beat_i as u32,
                    );
                    add_tone(
                        &mut b,
                        bar_start + beat_i as f32 * beat,
                        0.1,
                        190.0,
                        150.0,
                        0,
                        0.12,
                        0.002,
                    );
                }
            }
            if c.hats > 0.0 {
                for eighth in 0..8usize {
                    add_noise(
                        &mut b,
                        bar_start + eighth as f32 * beat * 0.5,
                        0.035,
                        c.hats,
                        80.0,
                        900 + bar as u32 * 7 + eighth as u32,
                    );
                }
            }
            if bar % 4 == 0 {
                add_noise(&mut b, bar_start, 0.3, 0.10, 9.0, 4000 + bar as u32);
            }
        }
    }

    normalize(&mut b, 0.72);
    b
}
