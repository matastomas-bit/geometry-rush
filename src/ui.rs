//! Immediate-mode UI: menus, level select, settings, help, pause, results, editor palette.
use crate::consts::*;
use crate::editor::{self, TOOLS};
use crate::render::{txt, txt_c, txt_r, tw};
use crate::{App, State};
use macroquad::prelude::*;
use std::collections::HashSet;

pub fn hit(r: Rect, p: Vec2) -> bool {
    p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h
}

fn panel(r: Rect, accent: Color) {
    draw_rectangle(r.x + 5.0, r.y + 7.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.025, 0.045, 0.085, 0.95));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, with_alpha(accent, 0.55));
    draw_rectangle(r.x, r.y, r.w, 3.0, accent);
}

fn dim(amount: f32) {
    draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.01, 0.02, 0.04, amount));
}

fn fmt_time(t: f64) -> String {
    format!("{:.1}s", t)
}

impl App {
    /* ---------- primitives ---------- */

    pub fn button_col(&mut self, r: Rect, label: &str, primary: bool, accent: Color) -> bool {
        let hover = hit(r, self.mouse);
        let bg = if primary {
            if hover {
                mix(accent, WHITE, 0.18)
            } else {
                accent
            }
        } else if hover {
            mix(rgb(0x0d1830), accent, 0.22)
        } else {
            Color::new(0.035, 0.065, 0.12, 0.94)
        };
        draw_rectangle(r.x, r.y, r.w, r.h, bg);
        if !primary {
            draw_rectangle(r.x, r.y, r.w, 1.5, with_alpha(accent, 0.35));
        }
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            1.5,
            if hover {
                WHITE
            } else {
                with_alpha(if primary { WHITE } else { accent }, 0.6)
            },
        );
        let text_col = if primary {
            rgb(0x04101c)
        } else if hover {
            WHITE
        } else {
            with_alpha(WHITE, 0.9)
        };
        txt_c(self, label, r.x + r.w * 0.5, r.y + r.h * 0.5, 16.0, text_col);
        hover && self.mouse_clicked
    }

    pub fn button(&mut self, r: Rect, label: &str, primary: bool) -> bool {
        self.button_col(r, label, primary, rgb(0x38e8ff))
    }

    fn slider(&mut self, track: Rect, value: f32, idx: usize) -> Option<f32> {
        let knob = vec2(track.x + track.w * value.clamp(0.0, 1.0), track.y + track.h * 0.5);
        let hr = Rect::new(track.x - 8.0, track.y - 9.0, track.w + 16.0, track.h + 18.0);
        if self.mouse_clicked && (hit(hr, self.mouse) || (self.mouse - knob).length() < 12.0) {
            self.settings_drag = Some(idx);
        }
        if !is_mouse_button_down(MouseButton::Left) {
            if self.settings_drag == Some(idx) {
                self.settings_drag = None;
            }
        }
        let active = self.settings_drag == Some(idx);
        draw_rectangle(
            track.x,
            track.y,
            track.w,
            track.h,
            Color::new(1.0, 1.0, 1.0, 0.12),
        );
        draw_rectangle(
            track.x,
            track.y,
            track.w * value.clamp(0.0, 1.0),
            track.h,
            rgb(0x38e8ff),
        );
        draw_circle(knob.x, knob.y, 8.0, if active { WHITE } else { rgb(0xbfefff) });
        if active {
            let t = ((self.mouse.x - track.x) / track.w).clamp(0.0, 1.0);
            if (t - value).abs() > 0.001 {
                return Some(t);
            }
        }
        None
    }

    pub fn apply_settings(&mut self) {
        self.audio.sfx_volume = self.save.settings.sfx;
        self.audio.set_music_volume(self.save.settings.music);
        self.particles.scale = self.save.settings.particles.max(0.0);
    }

    /* ---------- screens ---------- */

    pub fn draw_ui(&mut self) {
        match self.state {
            State::Menu => self.menu_screen(),
            State::Levels => self.levels_screen(),
            State::Settings => self.settings_screen(),
            State::Help => self.help_screen(),
            State::Paused => self.pause_screen(),
            State::Complete => self.complete_screen(),
            State::Editor => self.editor_ui(),
            _ => {}
        }
        self.toast_ui();
    }

    fn menu_screen(&mut self) {
        dim(0.42);

        txt_c(self, "GEOMETRY", 480.0, 108.0, 62.0, rgb(0x38e8ff));
        txt_c(self, "RUSH", 480.0, 166.0, 62.0, WHITE);
        txt_c(
            self,
            "NEON PRECISION PLATFORMER  -  6 ORIGINAL TRACKS",
            480.0,
            196.0,
            13.0,
            with_alpha(WHITE, 0.55),
        );

        let bw = 300.0;
        let x = 480.0 - bw * 0.5;
        if self.button(Rect::new(x, 226.0, bw, 48.0), "PLAY", true) {
            let idx = (self.save.last_level as usize).min(self.levels.len().saturating_sub(1));
            self.start_level(idx, false);
            return;
        }
        if self.button(Rect::new(x, 282.0, bw, 44.0), "LEVELS", false) {
            self.state = State::Levels;
            return;
        }
        if self.button(Rect::new(x, 334.0, bw, 44.0), "EDITOR", false) {
            self.enter_editor();
            return;
        }
        if self.button(Rect::new(x, 386.0, bw, 44.0), "SETTINGS", false) {
            self.state = State::Settings;
            return;
        }
        if self.button(Rect::new(x, 438.0, bw, 44.0), "HOW TO PLAY", false) {
            self.state = State::Help;
            return;
        }

        let last = self
            .levels
            .get((self.save.last_level as usize).min(self.levels.len().saturating_sub(1)))
            .map(|l| l.name.clone())
            .unwrap_or_default();
        txt_c(
            self,
            &format!("CONTINUE: {}", last.to_uppercase()),
            480.0,
            500.0,
            12.0,
            with_alpha(WHITE, 0.5),
        );

        let mut done = 0;
        let mut coins = 0;
        for lvl in &self.levels {
            let rec = self.save.record_of(&lvl.id);
            if rec.done {
                done += 1;
            }
            coins += rec.coins.len();
        }
        txt(
            self,
            &format!("COMPLETED {}/{}   -   COINS {}", done, self.levels.len(), coins),
            18.0,
            518.0,
            13.0,
            with_alpha(WHITE, 0.6),
        );
        txt_r(
            self,
            "SPACE / CLICK = JUMP   -   P = PAUSE   -   R = RESTART",
            942.0,
            518.0,
            12.0,
            with_alpha(WHITE, 0.35),
        );
    }

    fn levels_screen(&mut self) {
        dim(0.55);
        if self.button(Rect::new(18.0, 18.0, 110.0, 36.0), "< BACK", false) {
            self.state = State::Menu;
            return;
        }
        txt_c(self, "SELECT LEVEL", 480.0, 36.0, 28.0, WHITE);

        let card_w = 292.0;
        let card_h = 90.0;
        let gap = 10.0;
        let x0 = 27.0;
        let y0 = 84.0;

        for i in 0..self.levels.len() {
            let col = i % 3;
            let row = i / 3;
            let r = Rect::new(
                x0 + col as f32 * (card_w + gap),
                y0 + row as f32 * (card_h + gap),
                card_w,
                card_h,
            );
            let lvl = self.levels[i].clone();
            let rec = self.save.record_of(&lvl.id);
            let accent = hex_color(&lvl.color);
            let hover = hit(r, self.mouse);

            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                if hover {
                    mix(rgb(0x081426), accent, 0.18)
                } else {
                    Color::new(0.025, 0.05, 0.09, 0.94)
                },
            );
            draw_rectangle(r.x, r.y, 6.0, r.h, accent);
            draw_rectangle_lines(
                r.x,
                r.y,
                r.w,
                r.h,
                1.5,
                if hover { WHITE } else { with_alpha(accent, 0.4) },
            );

            txt(
                self,
                &format!(
                    "LEVEL {}  -  {}",
                    i + 1,
                    DIFFICULTY[i.min(DIFFICULTY.len() - 1)]
                ),
                r.x + 18.0,
                r.y + 22.0,
                11.0,
                with_alpha(WHITE, 0.55),
            );
            txt_r(
                self,
                crate::audio::MusicKind::for_theme(lvl.bg).title(),
                r.x + r.w - 16.0,
                r.y + 50.0,
                10.0,
                with_alpha(accent, 0.55),
            );
            txt(self, &lvl.name, r.x + 18.0, r.y + 50.0, 23.0, accent);
            txt(
                self,
                &format!("BEST {}%", rec.best),
                r.x + 18.0,
                r.y + 71.0,
                12.0,
                with_alpha(WHITE, 0.7),
            );
            txt(
                self,
                &format!("COINS {}/3", rec.coins.len().min(3)),
                r.x + 120.0,
                r.y + 71.0,
                12.0,
                rgb(0xffe45e),
            );
            if rec.done {
                txt_r(self, "CLEARED", r.x + r.w - 16.0, r.y + 21.0, 11.0, rgb(0x58ff9a));
            }
            draw_rectangle(
                r.x + 18.0,
                r.y + r.h - 10.0,
                r.w - 36.0,
                5.0,
                Color::new(1.0, 1.0, 1.0, 0.12),
            );
            draw_rectangle(
                r.x + 18.0,
                r.y + r.h - 10.0,
                (r.w - 36.0) * (rec.best as f32 / 100.0),
                5.0,
                accent,
            );

            if hover && self.mouse_clicked {
                self.start_level(i, false);
                return;
            }
        }

        if let Some(custom) = self.save.custom_level.clone() {
            let i = self.levels.len();
            let col = i % 3;
            let row = i / 3;
            let r = Rect::new(
                x0 + col as f32 * (card_w + gap),
                y0 + row as f32 * (card_h + gap),
                card_w,
                card_h,
            );
            let accent = rgb(0x38e8ff);
            let hover = hit(r, self.mouse);
            let coin_count = custom
                .objects
                .iter()
                .filter(|o| o.kind == ObjType::Coin)
                .count();
            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                if hover {
                    mix(rgb(0x081426), accent, 0.18)
                } else {
                    Color::new(0.025, 0.05, 0.09, 0.94)
                },
            );
            draw_rectangle(r.x, r.y, 6.0, r.h, accent);
            draw_rectangle_lines(
                r.x,
                r.y,
                r.w,
                r.h,
                1.5,
                if hover { WHITE } else { with_alpha(accent, 0.4) },
            );
            txt(
                self,
                "CUSTOM  -  EDITOR",
                r.x + 18.0,
                r.y + 22.0,
                11.0,
                with_alpha(WHITE, 0.55),
            );
            txt_r(
                self,
                crate::audio::MusicKind::for_theme(custom.bg).title(),
                r.x + r.w - 16.0,
                r.y + 50.0,
                10.0,
                with_alpha(accent, 0.55),
            );
            txt(self, &custom.name, r.x + 18.0, r.y + 50.0, 23.0, accent);
            txt(
                self,
                &format!("{} TILES", custom.length),
                r.x + 18.0,
                r.y + 71.0,
                12.0,
                with_alpha(WHITE, 0.7),
            );
            txt(
                self,
                &format!("COINS {}", coin_count),
                r.x + 130.0,
                r.y + 71.0,
                12.0,
                rgb(0xffe45e),
            );
            if hover && self.mouse_clicked {
                self.start_custom(custom, false);
                return;
            }
        }

        let known: HashSet<String> = self.levels.iter().map(|l| l.id.clone()).collect();
        let mut done = 0;
        let mut coins = 0;
        for (id, rec) in &self.save.records {
            if known.contains(id) {
                if rec.done {
                    done += 1;
                }
                coins += rec.coins.len();
            }
        }
        txt(
            self,
            &format!(
                "PROGRESS: {}/{} LEVELS CLEARED  -  {} COINS",
                done,
                self.levels.len(),
                coins
            ),
            28.0,
            512.0,
            13.0,
            with_alpha(WHITE, 0.55),
        );
    }

    fn settings_screen(&mut self) {
        dim(0.55);
        if self.button(Rect::new(18.0, 18.0, 110.0, 36.0), "< BACK", false) {
            self.state = State::Menu;
            self.save.persist();
            return;
        }
        txt_c(self, "SETTINGS", 480.0, 36.0, 28.0, WHITE);

        panel(Rect::new(220.0, 78.0, 520.0, 392.0), rgb(0x38e8ff));

        let label_x = 250.0;
        let track_x = 460.0;
        let track_w = 170.0;
        let value_x = 716.0;

        let items: [(&str, f32, usize); 4] = [
            ("MUSIC", self.save.settings.music, 0),
            ("SOUND EFFECTS", self.save.settings.sfx, 1),
            ("PARTICLES", self.save.settings.particles, 2),
            ("SCREEN SHAKE", self.save.settings.shake, 3),
        ];

        let mut changed: Option<(usize, f32)> = None;
        for (row, (label, value, idx)) in items.iter().enumerate() {
            let y = 126.0 + row as f32 * 58.0;
            txt(self, label, label_x, y + 14.0, 15.0, with_alpha(WHITE, 0.85));
            let track = Rect::new(track_x, y, track_w, 8.0);
            if let Some(v) = self.slider(track, *value, *idx) {
                changed = Some((*idx, v));
            }
            txt_r(
                self,
                &format!("{}%", (*value * 100.0).round() as i32),
                value_x,
                y + 14.0,
                14.0,
                rgb(0x38e8ff),
            );
        }

        if let Some((idx, v)) = changed {
            match idx {
                0 => self.save.settings.music = v,
                1 => self.save.settings.sfx = v,
                2 => self.save.settings.particles = v,
                _ => self.save.settings.shake = v,
            }
            self.apply_settings();
            self.save.persist();
        }

        let full = self.save.settings.fullscreen;
        if self.button(
            Rect::new(250.0, 356.0, 210.0, 38.0),
            if full { "FULLSCREEN: ON" } else { "FULLSCREEN: OFF" },
            false,
        ) {
            self.save.settings.fullscreen = !full;
            set_fullscreen(self.save.settings.fullscreen);
            self.save.persist();
        }

        let wipe_armed = self.wipe_armed > 0.0;
        if self.button_col(
            Rect::new(478.0, 356.0, 232.0, 38.0),
            if wipe_armed {
                "CLICK AGAIN TO CONFIRM"
            } else {
                "ERASE ALL PROGRESS"
            },
            false,
            rgb(0xff5c72),
        ) {
            if wipe_armed {
                self.save.records.clear();
                self.save.persist();
                self.wipe_armed = 0.0;
                self.set_toast("PROGRESS ERASED");
            } else {
                self.wipe_armed = 4.0;
            }
        }

        let low = self.save.settings.low;
        if self.button(
            Rect::new(250.0, 404.0, 210.0, 38.0),
            if low { "LOW POWER: ON" } else { "LOW POWER: OFF" },
            false,
        ) {
            self.save.settings.low = !low;
            self.save.persist();
        }

        txt(
            self,
            &format!("FPS: {}", self.fps.round() as i32),
            480.0,
            432.0,
            12.0,
            with_alpha(WHITE, 0.45),
        );
        txt_c(
            self,
            "Settings are saved automatically.",
            480.0,
            452.0,
            11.0,
            with_alpha(WHITE, 0.35),
        );
    }

    fn help_screen(&mut self) {
        dim(0.55);
        if self.button(Rect::new(18.0, 18.0, 110.0, 36.0), "< BACK", false) {
            self.state = State::Menu;
            return;
        }
        txt_c(self, "HOW TO PLAY", 480.0, 36.0, 28.0, WHITE);
        panel(Rect::new(180.0, 78.0, 600.0, 414.0), rgb(0x38e8ff));

        let x = 210.0;
        let mut y = 108.0;
        let lines: [(&str, &str); 11] = [
            ("SPACE / UP / W / CLICK", "Jump, fly and flip"),
            ("HOLD", "Steer the ship and wave, lengthen robot jumps"),
            ("P / ESC", "Pause the run"),
            ("R", "Restart the run"),
            ("PRACTICE", "Respawn at green checkpoints"),
            ("CUBE", "Tap to jump"),
            ("SHIP", "Hold to rise, release to fall"),
            ("BALL", "Tap to flip gravity"),
            ("UFO", "Tap for small hops"),
            ("WAVE", "Hold to angle up, release to angle down"),
            ("SPIDER", "Tap to flip gravity instantly"),
        ];
        for (key, desc) in lines {
            if key == "CUBE" {
                txt(self, "GAME MODES", x, y + 10.0, 16.0, rgb(0x38e8ff));
                y += 28.0;
            }
            txt(self, key, x, y, 14.0, rgb(0xffe45e));
            txt(self, desc, x + 230.0, y, 14.0, with_alpha(WHITE, 0.8));
            y += 26.0;
        }
        txt_c(
            self,
            "Collect 3 coins per level and reach the goal!",
            480.0,
            474.0,
            13.0,
            with_alpha(WHITE, 0.5),
        );
    }

    fn pause_screen(&mut self) {
        dim(0.62);
        panel(Rect::new(300.0, 84.0, 360.0, 380.0), rgb(0x38e8ff));
        txt_c(self, "PAUSED", 480.0, 116.0, 30.0, WHITE);

        let pct = (self.percent() * 100.0).floor() as i32;
        let coins = self.coins.len();
        let total = self.world.as_ref().map(|w| w.total_coins).unwrap_or(0);
        txt_c(
            self,
            &format!(
                "{}%   |   ATTEMPT {}   |   COINS {}/{}   |   {}",
                pct,
                self.attempts,
                coins,
                total,
                fmt_time(self.run_time)
            ),
            480.0,
            148.0,
            12.0,
            with_alpha(WHITE, 0.7),
        );

        if let Some(w) = &self.world {
            txt_c(
                self,
                &format!(
                    "TRACK  -  {}",
                    crate::audio::MusicKind::for_theme(w.theme_index).title()
                ),
                480.0,
                162.0,
                10.0,
                with_alpha(rgb(0x38e8ff), 0.7),
            );
        }

        if self.button(Rect::new(330.0, 176.0, 300.0, 42.0), "RESUME", true) {
            self.toggle_pause();
            return;
        }
        if self.button(Rect::new(330.0, 226.0, 300.0, 42.0), "RESTART", false) {
            self.restart_run();
            return;
        }
        let practice_label = if self.practice {
            "PRACTICE: ON"
        } else {
            "PRACTICE: OFF"
        };
        if self.button(Rect::new(330.0, 276.0, 300.0, 42.0), practice_label, false) {
            let on = !self.practice;
            self.set_practice(on);
            self.set_toast(if on {
                "PRACTICE ON - CHECKPOINTS ACTIVE"
            } else {
                "PRACTICE OFF"
            });
        }
        if self.button(Rect::new(330.0, 326.0, 300.0, 42.0), "MAIN MENU", false) {
            self.enter_menu();
            return;
        }
        txt_c(
            self,
            "P / ESC to resume",
            480.0,
            404.0,
            11.0,
            with_alpha(WHITE, 0.4),
        );
    }

    fn complete_screen(&mut self) {
        dim(0.66);
        let accent = self
            .world
            .as_ref()
            .map(|w| w.color)
            .unwrap_or(rgb(0x38e8ff));
        panel(Rect::new(250.0, 62.0, 460.0, 416.0), accent);

        txt_c(self, "LEVEL COMPLETE", 480.0, 92.0, 16.0, with_alpha(WHITE, 0.65));
        let name = self
            .world
            .as_ref()
            .map(|w| w.name.to_uppercase())
            .unwrap_or_default();
        txt_c(self, &name, 480.0, 126.0, 30.0, accent);
        txt_c(self, "* * *", 480.0, 160.0, 26.0, rgb(0xffe45e));

        if self.complete_new_record {
            let r = Rect::new(390.0, 178.0, 180.0, 26.0);
            draw_rectangle(r.x, r.y, r.w, r.h, with_alpha(rgb(0xffe45e), 0.18));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, rgb(0xffe45e));
            txt_c(self, "FIRST-TRY CLEAR!", 480.0, 191.0, 12.0, rgb(0xffe45e));
        }

        let total = self.world.as_ref().map(|w| w.total_coins).unwrap_or(0);
        let stats: [(&str, String); 3] = [
            ("TIME", fmt_time(self.run_time)),
            ("ATTEMPTS", format!("{}", self.attempts)),
            ("COINS", format!("{} / {}", self.coins.len(), total)),
        ];
        for (i, (label, value)) in stats.iter().enumerate() {
            let x = 300.0 + i as f32 * 122.0;
            txt_c(self, label, x + 50.0, 230.0, 11.0, with_alpha(WHITE, 0.5));
            txt_c(self, value, x + 50.0, 258.0, 20.0, WHITE);
        }

        let is_last = self.level_index < 0 || self.level_index as usize + 1 >= self.levels.len();
        if self.button(
            Rect::new(296.0, 300.0, 170.0, 44.0),
            if is_last { "LEVEL SELECT" } else { "NEXT LEVEL" },
            true,
        ) {
            if !is_last && self.level_index >= 0 {
                self.start_level(self.level_index as usize + 1, false);
            } else {
                self.state = State::Levels;
                self.world = None;
                self.player = None;
                self.audio.play_music(crate::audio::MusicKind::Menu);
            }
            return;
        }
        if self.button(Rect::new(476.0, 300.0, 188.0, 44.0), "RETRY", false) {
            self.restart_run();
            return;
        }
        if self.button(Rect::new(360.0, 356.0, 240.0, 42.0), "MAIN MENU", false) {
            self.enter_menu();
            return;
        }
        txt_c(
            self,
            "Tip: practice mode makes tough levels much easier.",
            480.0,
            428.0,
            11.0,
            with_alpha(WHITE, 0.4),
        );
    }

    fn toast_ui(&mut self) {
        let Some(t) = self.toast.clone() else { return };
        let alpha = (t.t / 0.35).clamp(0.0, 1.0) * 0.95;
        let w = tw(self, &t.text, 14.0) + 44.0;
        let r = Rect::new(480.0 - w * 0.5, 492.0, w, 32.0);
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            Color::new(0.02, 0.05, 0.09, 0.88 * alpha),
        );
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            1.0,
            with_alpha(rgb(0x38e8ff), 0.7 * alpha),
        );
        txt_c(
            self,
            &t.text,
            480.0,
            r.y + 16.0,
            14.0,
            with_alpha(WHITE, alpha),
        );
    }

    /* ---------- editor UI ---------- */

    fn editor_ui(&mut self) {
        // Top bar.
        draw_rectangle(0.0, 0.0, VW, 44.0, Color::new(0.02, 0.04, 0.08, 0.96));
        draw_rectangle(0.0, 43.0, VW, 2.0, with_alpha(rgb(0x38e8ff), 0.5));

        if self.button(editor::back_rect(), "< BACK", false) {
            self.exit_editor();
            return;
        }
        if self.button_col(editor::clear_rect(), "CLEAR", false, rgb(0xff5c72)) {
            self.editor_clear();
        }
        if self.button(editor::save_rect(), "SAVE", false) {
            self.editor_save();
        }
        if self.button(editor::test_rect(), "TEST", true) {
            self.editor_test();
            return;
        }
        txt_c(self, "LEVEL EDITOR", 360.0, 22.0, 20.0, with_alpha(WHITE, 0.8));

        // Palette.
        let pr = editor::palette_rect();
        panel(pr, rgb(0x38e8ff));
        for (rect, idx) in editor::palette_cells() {
            let (tool, label) = TOOLS[idx];
            let selected = self.editor.tool == tool;
            let hover = hit(rect, self.mouse);
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                if selected {
                    with_alpha(rgb(0x38e8ff), 0.25)
                } else if hover {
                    Color::new(1.0, 1.0, 1.0, 0.08)
                } else {
                    Color::new(1.0, 1.0, 1.0, 0.03)
                },
            );
            draw_rectangle_lines(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                1.0,
                if selected {
                    rgb(0x38e8ff)
                } else {
                    Color::new(1.0, 1.0, 1.0, 0.1)
                },
            );
            txt_c(
                self,
                label,
                rect.x + rect.w * 0.5,
                rect.y + rect.h * 0.5,
                10.0,
                if selected { WHITE } else { with_alpha(WHITE, 0.7) },
            );
            if hover && self.mouse_clicked {
                self.editor.tool = tool;
                self.audio.play_sfx(crate::audio::Sfx::Click);
            }
        }

        // Hint strip.
        draw_rectangle(0.0, 506.0, VW, 34.0, Color::new(0.02, 0.04, 0.08, 0.82));
        txt(
            self,
            "LMB PLACE  |  RMB ERASE  |  A/D or WHEEL PAN  |  GAP removes floor  |  TEST plays your level",
            18.0,
            527.0,
            12.0,
            with_alpha(WHITE, 0.6),
        );
        let tool_name = TOOLS
            .iter()
            .find(|(t, _)| *t == self.editor.tool)
            .map(|(_, l)| *l)
            .unwrap_or("?");
        txt_r(
            self,
            &format!("TOOL: {}", tool_name),
            942.0,
            527.0,
            12.0,
            rgb(0x38e8ff),
        );
    }
}

/* end of UI */
