//! Geometry Rush - a native Rust port of the neon platformer.
//!
//! Controls: Space / Up / W / left click = jump & fly, P or Esc = pause,
//! R = restart, mouse = menus and the level editor.

mod audio;
mod consts;
mod editor;
mod game;
mod levels;
mod particles;
mod render;
mod save;
mod ui;
mod world;

use audio::{Audio, MusicKind};
use consts::*;
use editor::Editor;
use game::{Checkpoint, InputState, Player};
use levels::LevelDef;
use macroquad::prelude::*;
use particles::Particles;
use save::SaveData;
use std::collections::HashSet;
use world::{Backdrop, World};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Menu,
    Levels,
    Settings,
    Help,
    Playing,
    Paused,
    Dead,
    Complete,
    Editor,
}

#[derive(Clone)]
pub struct Toast {
    pub text: String,
    pub t: f32,
}

pub struct App {
    pub state: State,
    pub levels: Vec<LevelDef>,
    pub level_index: i32,
    pub save: SaveData,

    pub world: Option<World>,
    pub player: Option<Player>,
    pub particles: Particles,
    pub audio: Audio,
    pub input: InputState,

    pub practice: bool,
    pub attempts: u32,
    pub deaths: u32,
    pub coins: HashSet<i32>,
    pub checkpoint: Option<Checkpoint>,
    pub speed_index: usize,

    pub run_time: f64,
    pub cam_x: f32,
    pub shake: f32,
    pub flash: f32,
    pub flash_color: Color,
    pub dead_timer: f32,
    pub acc: f32,
    pub time: f64,

    pub toast: Option<Toast>,
    pub editor: Editor,

    pub mouse: Vec2,
    pub wheel: Vec2,
    pub mouse_clicked: bool,
    pub right_clicked: bool,
    pub settings_drag: Option<usize>,
    pub wipe_armed: f32,

    pub complete_first_clear: bool,
    pub complete_new_record: bool,

    pub font: Option<Font>,
    pub backdrops: Vec<Backdrop>,
    pub target: RenderTarget,
    pub fps: f32,

    pub shot_timer: f32,
    pub shot_path: Option<String>,
    pub shot_menu: bool,
}

impl App {
    async fn new() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let shot_path = if args.iter().any(|a| a == "--shot") {
            Some("screenshot.png".to_string())
        } else if args.iter().any(|a| a == "--shot-menu") {
            Some("screenshot-menu.png".to_string())
        } else if let Some(pos) = args.iter().position(|a| a == "--screen") {
            args.get(pos + 1)
                .map(|name| format!("screenshot-{}.png", name))
        } else {
            None
        };
        let shot_menu = args.iter().any(|a| a == "--shot-menu");
        let shot_screen = args
            .iter()
            .position(|a| a == "--screen")
            .and_then(|pos| args.get(pos + 1).cloned());
        // Debug helper: `--at <tiles>[,<tiles>]` teleports the player before a
        // screenshot so late sections of a level can be inspected.
        let at_pos = args
            .iter()
            .position(|a| a == "--at")
            .and_then(|pos| args.get(pos + 1))
            .and_then(|v| {
                let mut it = v.split(',');
                let x = it.next()?.parse::<f32>().ok()?;
                let y = it
                    .next()
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(6.0);
                Some((x, y))
            });

        let save = SaveData::load();
        let levels = levels::levels();
        let audio = Audio::new(save.settings.music, save.settings.sfx).await;
        let mut font = load_ttf_font("C:/Windows/Fonts/segoeui.ttf").await.ok();
        if font.is_none() {
            font = load_ttf_font("C:/Windows/Fonts/arial.ttf").await.ok();
        }
        let editor = Editor::from_saved(save.custom_level.as_ref());
        let mut target = render_target(VW as u32, VH as u32);
        target.texture.set_filter(FilterMode::Linear);

        let mut app = App {
            state: State::Menu,
            levels,
            level_index: -1,
            save,
            world: None,
            player: None,
            particles: Particles::new(1200),
            audio,
            input: InputState::default(),
            practice: false,
            attempts: 1,
            deaths: 0,
            coins: HashSet::new(),
            checkpoint: None,
            speed_index: 1,
            run_time: 0.0,
            cam_x: 0.0,
            shake: 0.0,
            flash: 0.0,
            flash_color: WHITE,
            dead_timer: 0.0,
            acc: 0.0,
            time: 0.0,
            toast: None,
            editor,
            mouse: vec2(VW * 0.5, VH * 0.5),
            wheel: Vec2::ZERO,
            mouse_clicked: false,
            right_clicked: false,
            settings_drag: None,
            wipe_armed: 0.0,
            complete_first_clear: false,
            complete_new_record: false,
            font,
            backdrops: world::make_backdrops(),
            target,
            fps: 60.0,
            shot_timer: 1.4,
            shot_path,
            shot_menu,
        };
        app.apply_settings();
        if app.save.settings.fullscreen {
            set_fullscreen(true);
        }
        if app.shot_path.is_some() {
            app.audio.set_music_volume(0.0);
            app.audio.sfx_volume = 0.0;
            let mut timer = 0.8;
            if let Some(name) = &shot_screen {
                match name.as_str() {
                    "levels" => app.state = State::Levels,
                    "settings" => app.state = State::Settings,
                    "help" => app.state = State::Help,
                    "editor" => app.enter_editor(),
                    "pause" => {
                        app.start_level(0, false);
                        app.state = State::Paused;
                    }
                    "complete" => {
                        app.start_level(0, false);
                        app.state = State::Complete;
                        app.complete_new_record = true;
                        app.coins.insert(1);
                        app.coins.insert(2);
                    }
                    "dead" => {
                        app.start_level(0, false);
                        app.state = State::Dead;
                    }
                    other if other.starts_with("level") => {
                        if let Ok(n) = other[5..].parse::<usize>() {
                            app.start_level(n.saturating_sub(1), false);
                        }
                    }
                    _ => {}
                }
            } else if !app.shot_menu {
                app.start_level(0, false);
                timer = 0.55;
            }
            app.shot_timer = timer;
            if let Some((ax, ay)) = at_pos {
                let px = ax * TILE;
                let mut mode = None;
                if let Some(w) = &app.world {
                    for o in &w.portals {
                        if o.cx < px {
                            if let Some(m) = o.kind.portal_mode() {
                                mode = Some(m);
                            }
                        }
                    }
                    app.cam_x =
                        (px - VW * 0.30).clamp(0.0, (w.length - VW).max(0.0));
                }
                if let Some(p) = &mut app.player {
                    p.x = px;
                    p.prev_x = px;
                    p.y = ay * TILE;
                    p.vy = 0.0;
                    if let Some(m) = mode {
                        p.mode = m;
                        p.r = m.radius();
                    }
                }
                app.shot_timer = 0.12;
            }
        } else {
            app.audio.play_music(MusicKind::Menu);
        }
        app
    }

    fn update_mouse(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / VW).min(sh / VH).max(0.0001);
        let ox = (sw - VW * scale) * 0.5;
        let oy = (sh - VH * scale) * 0.5;
        let (mx, my) = mouse_position();
        self.mouse = vec2((mx - ox) / scale, (my - oy) / scale);
        let (wx, wy) = mouse_wheel();
        self.wheel = vec2(wx, wy);
        self.mouse_clicked = is_mouse_button_pressed(MouseButton::Left);
        self.right_clicked = is_mouse_button_pressed(MouseButton::Right);
    }

    fn update(&mut self, dt: f32) {
        self.time += dt as f64;
        self.fps = self.fps * 0.92 + (1.0 / dt.max(0.0001)) * 0.08;
        self.shake = (self.shake - dt * 3.4).max(0.0);
        self.flash = (self.flash - dt * 2.2).max(0.0);
        self.wipe_armed = (self.wipe_armed - dt).max(0.0);
        if let Some(t) = &mut self.toast {
            t.t -= dt;
            if t.t <= 0.0 {
                self.toast = None;
            }
        }

        self.handle_keys();

        match self.state {
            State::Playing => self.update_playing(dt),
            State::Dead => self.update_dead(dt),
            State::Complete => self.update_complete(dt),
            State::Editor => self.update_editor(dt),
            _ => {}
        }
    }

    fn handle_keys(&mut self) {
        let jump_pressed = is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Up)
            || is_key_pressed(KeyCode::W);
        let jump_held = is_key_down(KeyCode::Space)
            || is_key_down(KeyCode::Up)
            || is_key_down(KeyCode::W)
            || is_mouse_button_down(MouseButton::Left);
        let inside = self.mouse.x >= 0.0
            && self.mouse.x <= VW
            && self.mouse.y >= 0.0
            && self.mouse.y <= VH;

        if self.state == State::Playing {
            if jump_pressed || (self.mouse_clicked && inside) {
                self.input.press_buffer = 0.14;
            }
            self.input.held = jump_held;
        } else {
            self.input.held = false;
        }

        if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
            match self.state {
                State::Playing | State::Paused => self.toggle_pause(),
                State::Editor => self.exit_editor(),
                State::Levels | State::Settings | State::Help => self.state = State::Menu,
                State::Complete => self.enter_menu(),
                _ => {}
            }
        }

        if is_key_pressed(KeyCode::R)
            && matches!(self.state, State::Playing | State::Paused | State::Dead)
        {
            self.restart_run();
        }

        if is_key_pressed(KeyCode::Enter) && self.state == State::Menu {
            let idx = (self.save.last_level as usize).min(self.levels.len().saturating_sub(1));
            self.start_level(idx, false);
        }
    }

    fn draw_frame(&mut self) {
        let target = self.target.clone();
        let mut screen_cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
        screen_cam.render_target = Some(target.clone());
        set_camera(&screen_cam);
        clear_background(rgb(0x04050b));

        match self.state {
            State::Editor => {
                render::draw_background(self, 4, self.editor.cam_x);
                let mut cam =
                    Camera2D::from_display_rect(Rect::new(self.editor.cam_x, 0.0, VW, VH));
                cam.render_target = Some(target.clone());
                set_camera(&cam);
                let gaps: Vec<i32> = self.editor.gaps.iter().copied().collect();
                render::draw_editor_scene(
                    self,
                    &gaps,
                    &self.editor.objects,
                    self.editor.finish.as_ref(),
                );
                set_camera(&screen_cam);
            }
            State::Menu | State::Levels | State::Settings | State::Help => {
                render::draw_background(self, 0, 0.0);
                render::draw_attract(self);
            }
            _ => {
                let (theme_index, cam_x) = match &self.world {
                    Some(w) => (w.theme_index, self.cam_x),
                    None => (0, self.cam_x),
                };
                render::draw_background(self, theme_index, cam_x);
                if self.world.is_some() {
                    let sh = self.shake * self.save.settings.shake;
                    let sx = if sh > 0.01 {
                        (self.time as f32 * 137.0).sin() * 14.0 * sh
                    } else {
                        0.0
                    };
                    let sy = if sh > 0.01 {
                        (self.time as f32 * 211.0).cos() * 11.0 * sh
                    } else {
                        0.0
                    };
                    let mut cam = Camera2D::from_display_rect(Rect::new(
                        self.cam_x + sx,
                        sy,
                        VW,
                        VH,
                    ));
                    cam.render_target = Some(target.clone());
                    set_camera(&cam);
                    render::draw_world_scene(self);
                    set_camera(&screen_cam);
                    render::draw_vignette(self);
                    render::draw_hud(self);
                }
            }
        }

        self.draw_ui();
        render::draw_flash(self);
        render::draw_speed_lines(self);

        set_default_camera();
        clear_background(BLACK);
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / VW).min(sh / VH);
        let dw = VW * scale;
        let dh = VH * scale;
        let dx = (sw - dw) * 0.5;
        let dy = (sh - dh) * 0.5;
        draw_texture_ex(
            &target.texture,
            dx,
            dy,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                flip_y: true,
                ..Default::default()
            },
        );
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Geometry Rush".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        high_dpi: false,
        sample_count: 1,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::new().await;

    loop {
        let dt = get_frame_time().min(0.05);
        app.update_mouse();
        app.update(dt);
        app.draw_frame();

        if let Some(path) = app.shot_path.clone() {
            app.shot_timer -= dt;
            if app.shot_timer <= 0.0 {
                if let Some(w) = &app.world {
                    println!(
                        "shot state={:?} theme={} name={} cam={:.1} player={:?} coins={}",
                        app.state,
                        w.theme_index,
                        w.name,
                        app.cam_x,
                        app.player.as_ref().map(|p| (p.x, p.y, p.mode)),
                        app.coins.len()
                    );
                } else {
                    println!("shot state={:?} no world", app.state);
                }
                get_screen_data().export_png(&path);
                break;
            }
        }

        next_frame().await;
    }
}
