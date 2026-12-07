//! All drawing code: parallax backdrop, world, player, HUD and the editor canvas.
use crate::consts::*;
use crate::world::{Backdrop, GameObject};
use crate::{App, State};
use macroquad::prelude::*;
use std::collections::HashSet;

/* ===================== TEXT HELPERS ===================== */

pub fn txt(app: &App, s: &str, x: f32, y: f32, size: f32, color: Color) {
    let mut params = TextParams {
        font_size: size as u16,
        color,
        ..Default::default()
    };
    params.font = app.font.as_ref();
    draw_text_ex(s, x, y, params);
}

pub fn tw(app: &App, s: &str, size: f32) -> f32 {
    measure_text(s, app.font.as_ref(), size as u16, 1.0).width
}

pub fn txt_c(app: &App, s: &str, cx: f32, cy: f32, size: f32, color: Color) {
    let w = tw(app, s, size);
    txt(app, s, cx - w * 0.5, cy + size * 0.34, size, color);
}

pub fn txt_r(app: &App, s: &str, rx: f32, cy: f32, size: f32, color: Color) {
    let w = tw(app, s, size);
    txt(app, s, rx - w, cy + size * 0.34, size, color);
}

/* ===================== SHAPE HELPERS ===================== */

pub fn rp(cx: f32, cy: f32, dx: f32, dy: f32, rot: f32) -> Vec2 {
    let (s, c) = rot.sin_cos();
    vec2(cx + dx * c - dy * s, cy + dx * s + dy * c)
}

pub fn rect_rot(cx: f32, cy: f32, w: f32, h: f32, rot: f32, col: Color) {
    let hw = w * 0.5;
    let hh = h * 0.5;
    let a = rp(cx, cy, -hw, -hh, rot);
    let b = rp(cx, cy, hw, -hh, rot);
    let c = rp(cx, cy, hw, hh, rot);
    let d = rp(cx, cy, -hw, hh, rot);
    draw_triangle(a, b, c, col);
    draw_triangle(a, c, d, col);
}

pub fn rect_rot_lines(cx: f32, cy: f32, w: f32, h: f32, rot: f32, thick: f32, col: Color) {
    let hw = w * 0.5;
    let hh = h * 0.5;
    let a = rp(cx, cy, -hw, -hh, rot);
    let b = rp(cx, cy, hw, -hh, rot);
    let c = rp(cx, cy, hw, hh, rot);
    let d = rp(cx, cy, -hw, hh, rot);
    draw_line(a.x, a.y, b.x, b.y, thick, col);
    draw_line(b.x, b.y, c.x, c.y, thick, col);
    draw_line(c.x, c.y, d.x, d.y, thick, col);
    draw_line(d.x, d.y, a.x, a.y, thick, col);
}

fn poly_fill(pts: &[Vec2], col: Color) {
    if pts.len() < 3 {
        return;
    }
    for i in 1..pts.len() - 1 {
        draw_triangle(pts[0], pts[i], pts[i + 1], col);
    }
}

fn poly_lines(pts: &[Vec2], thick: f32, col: Color) {
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        draw_line(a.x, a.y, b.x, b.y, thick, col);
    }
}

/* ===================== BACKGROUND ===================== */

fn draw_mountain_layer(pts: &[Vec2], off: f32, col: Color) {
    for i in 0..pts.len().saturating_sub(1) {
        let a = vec2(pts[i].x + off, pts[i].y);
        let b = vec2(pts[i + 1].x + off, pts[i + 1].y);
        if (a.x < -200.0 && b.x < -200.0) || (a.x > VW + 200.0 && b.x > VW + 200.0) {
            continue;
        }
        draw_triangle(a, b, vec2(a.x, VH), col);
        draw_triangle(b, vec2(b.x, VH), vec2(a.x, VH), col);
    }
}

pub fn sky_gradient(theme: Theme) {
    let steps = 54;
    for i in 0..steps {
        let t0 = i as f32 / steps as f32;
        let t1 = (i + 1) as f32 / steps as f32;
        let col = if t0 < 0.55 {
            mix(theme.sky[0], theme.sky[1], t0 / 0.55)
        } else {
            mix(theme.sky[1], theme.sky[2], (t0 - 0.55) / 0.45)
        };
        draw_rectangle(0.0, t0 * VH, VW, (t1 - t0) * VH + 1.0, col);
    }
}

pub fn draw_background(app: &App, theme_index: usize, cam_x: f32) {
    let theme = THEMES[theme_index % THEMES.len()];
    let bd: &Backdrop = &app.backdrops[theme_index % app.backdrops.len()];
    let time = app.time as f32;

    sky_gradient(theme);

    // Horizon haze behind the mountains.
    for i in 0..14 {
        let t = i as f32 / 14.0;
        let y = GROUND_Y - 170.0 + t * 170.0;
        draw_rectangle(
            0.0,
            y,
            VW,
            170.0 / 14.0 + 1.0,
            with_alpha(theme.glow, 0.004 + t * t * 0.018),
        );
    }

    // Glow orb.
    let gx = 720.0 - ((cam_x * 0.02 + time * 4.0) % 200.0);
    for i in (1..=10).rev() {
        let r = 260.0 * i as f32 / 10.0;
        draw_circle(gx, 150.0, r, with_alpha(theme.accent, 0.013));
    }

    // Stars.
    let par = cam_x * 0.035 + time * 7.0;
    for s in &bd.stars {
        let mut x = (s.x - par * s.speed) % 1400.0;
        if x < 0.0 {
            x += 1400.0;
        }
        let twinkle = 0.35 + 0.65 * (time * s.speed + s.phase).sin().abs();
        draw_rectangle(x, s.y, s.r, s.r, with_alpha(theme.star, twinkle * 0.9));
    }

    // Shooting stars.
    for i in 0..2usize {
        let t = (time * 0.65 + i as f32 * 2.1) % 4.2;
        if t < 1.35 {
            let sx = cam_x + t * 960.0;
            let sy = 50.0 + i as f32 * 150.0;
            let a = 1.0 - t / 1.35;
            draw_line(sx, sy, sx - 55.0, sy + 38.0, 2.0, with_alpha(theme.star, a));
            draw_line(sx - 12.0, sy + 8.0, sx - 42.0, sy + 34.0, 1.0, with_alpha(theme.star, a * 0.5));
        }
    }

    // Nebula clouds.
    let neb: [(f32, f32, Color); 3] = [
        (0.0, 70.0, with_alpha(theme.accent, 0.014)),
        (2.1, 120.0, with_alpha(mix(theme.accent, theme.glow, 0.5), 0.010)),
        (4.2, 200.0, with_alpha(theme.glow, 0.009)),
    ];
    for (i, (phase, base_y, col)) in neb.iter().enumerate() {
        let cx = (time * 10.0 * (0.45 + i as f32 * 0.35) + phase * 360.0 + cam_x * 0.04) % 1500.0 - 250.0;
        let cy = base_y + (time * 0.45 + i as f32 * 0.9).sin() * 16.0;
        for k in 1..=6 {
            let r = 190.0 * (7 - k) as f32 / 6.0;
            draw_circle(cx, cy, r, *col);
        }
    }

    // Parallax mountains.
    let far_shift = cam_x * 0.09 + time * 3.0;
    let mut far_off = -(far_shift % 1400.0);
    if far_off > 0.0 {
        far_off -= 1400.0;
    }
    let mut x = far_off;
    while x < VW {
        draw_mountain_layer(&bd.far, x, theme.mount1);
        x += 1400.0;
    }
    let near_shift = cam_x * 0.22 + time * 6.0;
    let mut near_off = -(near_shift % 1200.0);
    if near_off > 0.0 {
        near_off -= 1200.0;
    }
    let mut x = near_off;
    while x < VW {
        draw_mountain_layer(&bd.near, x, theme.mount2);
        x += 1200.0;
    }

    // Faint grid.
    let off_x = -((cam_x * 0.55) % 80.0);
    let mut x = off_x;
    while x < VW + 80.0 {
        draw_line(x, 0.0, x, VH, 1.0, Color::new(0.63, 0.86, 1.0, 0.055));
        x += 80.0;
    }
    let mut y = 0.0;
    while y < VH {
        draw_line(0.0, y, VW, y, 1.0, Color::new(0.63, 0.86, 1.0, 0.045));
        y += 80.0;
    }

    // Drifting geometric shapes for extra depth.
    let period = VW + 200.0;
    for i in 0..7usize {
        let s = i as f32;
        let speed = 16.0 + (i % 3) as f32 * 10.0;
        let mut x = (s * 173.0 - time * speed - cam_x * 0.15) % period;
        if x < 0.0 {
            x += period;
        }
        let x = x - 100.0;
        let y = 100.0 + (s * 137.0) % 290.0 + (time * 0.6 + s).sin() * 12.0;
        let rot = time * (0.3 + (i % 3) as f32 * 0.2) + s;
        let size = 8.0 + (i % 4) as f32 * 5.0;
        if i % 2 == 0 {
            rect_rot(x, y, size, size, rot, with_alpha(theme.accent, 0.05));
            rect_rot_lines(x, y, size, size, rot, 1.5, with_alpha(theme.accent, 0.09));
        } else {
            let p1 = rp(x, y, 0.0, -size, rot);
            let p2 = rp(x, y, size * 0.9, size * 0.7, rot);
            let p3 = rp(x, y, -size * 0.9, size * 0.7, rot);
            draw_triangle(p1, p2, p3, with_alpha(theme.accent, 0.05));
            draw_line(p1.x, p1.y, p2.x, p2.y, 1.0, with_alpha(theme.accent, 0.09));
            draw_line(p2.x, p2.y, p3.x, p3.y, 1.0, with_alpha(theme.accent, 0.09));
            draw_line(p3.x, p3.y, p1.x, p1.y, 1.0, with_alpha(theme.accent, 0.09));
        }
    }

    // Foreground dust motes.
    let dperiod = VW + 120.0;
    for i in 0..24usize {
        let s = i as f32;
        let speed = 26.0 + (i % 5) as f32 * 20.0;
        let mut x = (s * 97.0 - time * speed - cam_x * 0.45) % dperiod;
        if x < 0.0 {
            x += dperiod;
        }
        let x = x - 60.0;
        let y = 40.0 + (s * 61.0) % (VH - 80.0) + (time * 0.8 + s).sin() * 8.0;
        let a = 0.05 + 0.05 * (time * 2.0 + s).sin().abs();
        draw_circle(x, y, 1.2 + (i % 3) as f32 * 0.6, with_alpha(WHITE, a));
    }
}

/// Scrolling stage behind the main menu, like the original attract mode.
pub fn draw_attract(app: &App) {
    let theme = THEMES[0];
    let t = app.time as f32;
    let scroll = t * 150.0;

    let mut base = -(scroll % 1200.0);
    while base < VW {
        draw_rectangle(base, GROUND_Y, 1200.0, VH - GROUND_Y, theme.floor);
        draw_line(base, GROUND_Y, base + 1200.0, GROUND_Y, 3.0, theme.accent);
        for k in 0..20 {
            let hx = base + k as f32 * 60.0;
            draw_line(hx, GROUND_Y, hx - 30.0, VH, 1.0, with_alpha(theme.accent, 0.15));
        }
        for k in 0..4 {
            let sx = base + 300.0 + k as f32 * 320.0;
            draw_triangle(
                vec2(sx - 24.0, GROUND_Y),
                vec2(sx, GROUND_Y - 50.0),
                vec2(sx + 24.0, GROUND_Y),
                rgb(0x0b1828),
            );
            draw_line(sx - 24.0, GROUND_Y, sx, GROUND_Y - 50.0, 2.0, theme.accent);
            draw_line(sx, GROUND_Y - 50.0, sx + 24.0, GROUND_Y, 2.0, theme.accent);
        }
        base += 1200.0;
    }

    // Bouncing cube.
    let phase = (t % 1.5) / 1.5;
    let jump = if phase < 0.6 {
        (phase / 0.6 * std::f32::consts::PI).sin() * 100.0
    } else {
        0.0
    };
    let rot = phase * std::f32::consts::TAU;
    rect_rot(180.0, GROUND_Y - 30.0 - jump, 42.0, 42.0, rot, rgb(0xffe45e));
    rect_rot_lines(180.0, GROUND_Y - 30.0 - jump, 42.0, 42.0, rot, 3.0, WHITE);
    rect_rot(
        180.0,
        GROUND_Y - 30.0 - jump,
        22.0,
        22.0,
        rot,
        Color::new(0.0, 0.0, 0.0, 0.25),
    );
}

/* ===================== WORLD ===================== */

fn draw_floor(app: &App) {
    let Some(w) = &app.world else { return };
    let theme = w.theme;
    for (x0, x1) in &w.floor_segs {
        if *x1 < app.cam_x - 40.0 || *x0 > app.cam_x + VW + 40.0 {
            continue;
        }
        let width = x1 - x0;
        draw_rectangle(
            *x0,
            GROUND_Y,
            width,
            VH - GROUND_Y + 2.0,
            theme.floor,
        );
        draw_rectangle(*x0, GROUND_Y - 3.0, width, 4.0, theme.accent);
        draw_rectangle(
            *x0,
            GROUND_Y - 7.0,
            width,
            4.0,
            with_alpha(theme.accent, 0.35),
        );
        draw_rectangle(
            *x0,
            GROUND_Y + 5.0,
            width,
            14.0,
            with_alpha(theme.accent, 0.20),
        );
        let start = (*x0 / 56.0).floor() * 56.0;
        let mut x = start;
        while x < *x1 + 56.0 {
            if x >= app.cam_x - 80.0 && x <= app.cam_x + VW + 80.0 {
                draw_line(
                    x,
                    GROUND_Y + 18.0,
                    x - 34.0,
                    VH,
                    1.0,
                    Color::new(1.0, 1.0, 1.0, 0.055),
                );
            }
            x += 56.0;
        }
        draw_line(*x0, GROUND_Y, *x0, VH, 2.0, with_alpha(theme.accent, 0.35));
        draw_line(*x1, GROUND_Y, *x1, VH, 2.0, with_alpha(theme.accent, 0.35));
    }
}

fn draw_ceiling(app: &App) {
    let Some(w) = &app.world else { return };
    let theme = w.theme;
    let x0 = app.cam_x - 20.0;
    draw_rectangle(x0, -20.0, VW + 40.0, CEIL_Y + 20.0, theme.floor);
    draw_rectangle(x0, CEIL_Y - 2.0, VW + 40.0, 3.0, theme.accent);
    draw_rectangle(
        x0,
        CEIL_Y - 14.0,
        VW + 40.0,
        12.0,
        with_alpha(theme.accent, 0.16),
    );
    let start = ((app.cam_x - 40.0) / 50.0).floor() * 50.0;
    let mut x = start;
    while x < app.cam_x + VW + 50.0 {
        draw_line(x, 0.0, x + 30.0, CEIL_Y, 1.0, Color::new(1.0, 1.0, 1.0, 0.06));
        x += 50.0;
    }
}

fn obj_x(o: &GameObject) -> f32 {
    if o.kind.is_solid() {
        o.x + o.w * 0.5
    } else {
        o.cx
    }
}

pub fn draw_object(
    app: &App,
    o: &GameObject,
    accent: Color,
    theme: Theme,
    coins: &HashSet<i32>,
    practice: bool,
) {
    let time = app.time as f32;
    match o.kind {
        ObjType::Block => {
            draw_rectangle(
                o.x - 4.0,
                o.y - 4.0,
                o.w + 8.0,
                o.h + 8.0,
                with_alpha(accent, 0.07),
            );
            draw_rectangle(o.x, o.y, o.w, o.h, rgb(0x0c1729));
            draw_rectangle_lines(o.x + 1.0, o.y + 1.0, o.w - 2.0, o.h - 2.0, 2.0, accent);
            draw_rectangle(o.x + 2.0, o.y + 2.0, o.w - 4.0, 3.0, with_alpha(accent, 0.22));
            let mut y = o.y + 12.0;
            while y < o.y + o.h - 4.0 {
                draw_rectangle(o.x + 6.0, y, o.w - 12.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.07));
                y += 18.0;
            }
        }
        ObjType::Slab => {
            draw_rectangle(o.x, o.y, o.w, o.h, rgb(0x0e1c30));
            draw_rectangle(o.x, o.y, o.w, 2.0, accent);
            draw_rectangle_lines(o.x + 0.5, o.y + 0.5, o.w - 1.0, o.h - 1.0, 1.0, with_alpha(accent, 0.6));
        }
        ObjType::Spike | ObjType::SpikeDown => {
            let half = TILE * 0.5;
            let up = if o.top_y < o.by { -1.0 } else { 1.0 };
            draw_triangle(
                vec2(o.cx - half - 5.0, o.by),
                vec2(o.cx, o.top_y + up * 10.0),
                vec2(o.cx + half + 5.0, o.by),
                with_alpha(accent, 0.12),
            );
            draw_triangle(
                vec2(o.cx - half, o.by),
                vec2(o.cx, o.top_y),
                vec2(o.cx + half, o.by),
                rgb(0x0a1524),
            );
            draw_line(o.cx - half, o.by, o.cx, o.top_y, 2.0, accent);
            draw_line(o.cx, o.top_y, o.cx + half, o.by, 2.0, accent);
            draw_line(o.cx + half, o.by, o.cx - half, o.by, 2.0, accent);
            let shrink = 9.0;
            let dir = if o.top_y > o.by { 1.0 } else { -1.0 };
            draw_triangle(
                vec2(o.cx - half + shrink, o.by + dir * shrink),
                vec2(o.cx, o.top_y - dir * shrink),
                vec2(o.cx + half - shrink, o.by + dir * shrink),
                with_alpha(accent, 0.25),
            );
        }
        ObjType::Saw => {
            let r = o.r;
            let rot = time * 3.2;
            let teeth = 10;
            let mut pts = Vec::with_capacity(teeth * 2);
            for i in 0..teeth * 2 {
                let a = i as f32 / (teeth * 2) as f32 * std::f32::consts::TAU + rot;
                let rr = if i % 2 == 0 { r } else { r * 0.74 };
                pts.push(vec2(o.cx + a.cos() * rr, o.cy + a.sin() * rr));
            }
            poly_fill(&pts, rgb(0x0a1420));
            poly_lines(&pts, 3.0, accent);
            draw_circle_lines(o.cx, o.cy, r * 0.42, 2.0, with_alpha(accent, 0.5));
            draw_circle(o.cx, o.cy, r * 0.12, accent);
        }
        ObjType::Coin => {
            if coins.contains(&o.id) {
                return;
            }
            let pulse = 1.0 + (time * 3.0 + o.id as f32).sin() * 0.06;
            draw_circle(o.cx, o.cy, 30.0 * pulse, with_alpha(rgb(0xffe45e), 0.15));
            draw_circle(o.cx, o.cy, 26.0 * pulse, with_alpha(rgb(0xffe45e), 0.2));
            let rot = time * 1.45 + o.id as f32 * 0.4;
            rect_rot(o.cx, o.cy, 22.0 * pulse, 22.0 * pulse, rot, rgb(0xffe45e));
            rect_rot_lines(o.cx, o.cy, 22.0 * pulse, 22.0 * pulse, rot, 2.0, rgb(0xfff8c9));
            rect_rot(o.cx, o.cy, 10.0 * pulse, 10.0 * pulse, rot, Color::new(1.0, 1.0, 1.0, 0.7));
            // Sparkle rays.
            let ray = time * 2.2 + o.id as f32;
            for k in 0..4 {
                let a = ray + k as f32 * std::f32::consts::FRAC_PI_2;
                let r0 = 15.0 * pulse;
                let r1 = 24.0 * pulse + (time * 5.0 + k as f32).sin().abs() * 4.0;
                draw_line(
                    o.cx + a.cos() * r0,
                    o.cy + a.sin() * r0,
                    o.cx + a.cos() * r1,
                    o.cy + a.sin() * r1,
                    1.5,
                    with_alpha(rgb(0xfff8c9), 0.55),
                );
            }
        }
        ObjType::Check => {
            let a = if practice { 0.85 } else { 0.28 };
            draw_rectangle(o.cx - 7.0, 70.0, 14.0, GROUND_Y - 70.0, with_alpha(rgb(0x38e8ff), a));
            draw_rectangle_lines(
                o.cx - 7.0,
                70.0,
                14.0,
                GROUND_Y - 70.0,
                2.0,
                with_alpha(rgb(0x9ff4ff), a),
            );
            let bob = (time * 2.0).sin() * 8.0;
            let flag = if practice { rgb(0x38e8ff) } else { rgb(0x376080) };
            rect_rot(o.cx, 190.0 - bob, 22.0, 22.0, std::f32::consts::FRAC_PI_4, flag);
            rect_rot_lines(
                o.cx,
                190.0 - bob,
                22.0,
                22.0,
                std::f32::consts::FRAC_PI_4,
                2.0,
                rgb(0xd8ffff),
            );
        }
        ObjType::OrbY | ObjType::OrbB | ObjType::OrbP => {
            let col = match o.kind {
                ObjType::OrbB => rgb(0x38a8ff),
                ObjType::OrbP => rgb(0xff3fa4),
                _ => rgb(0xffe45e),
            };
            let pulse = 1.0 + (time * 4.0 + o.cx * 0.01).sin() * 0.08;
            draw_circle(o.cx, o.cy, 28.0 * pulse, with_alpha(col, 0.18));
            draw_circle_lines(o.cx, o.cy, 15.0 * pulse, 3.0, col);
            draw_circle(o.cx, o.cy, 5.0 * pulse, col);
            draw_circle_lines(o.cx, o.cy, 21.0 * pulse, 1.0, with_alpha(col, 0.6));
        }
        ObjType::PadY | ObjType::PadP => {
            let col = if o.kind == ObjType::PadP {
                rgb(0xff3fa4)
            } else {
                rgb(0xffe45e)
            };
            draw_triangle(
                vec2(o.cx - 18.0, o.by),
                vec2(o.cx, o.by - 13.0),
                vec2(o.cx + 18.0, o.by),
                col,
            );
            draw_line(o.cx - 18.0, o.by, o.cx, o.by - 13.0, 1.5, WHITE);
            draw_line(o.cx, o.by - 13.0, o.cx + 18.0, o.by, 1.5, WHITE);
            draw_ellipse(o.cx, o.by - 6.0, 24.0, 10.0, 0.0, with_alpha(col, 0.25));
        }
        k if k.is_portal() => {
            let col = k.portal_color();
            let (cx, cy) = (o.cx, o.cy);
            let (w, h) = (34.0, 39.0);
            draw_rectangle(
                cx - 13.0,
                CEIL_Y,
                26.0,
                GROUND_Y - CEIL_Y,
                with_alpha(col, 0.07),
            );
            draw_rectangle(
                cx - 1.5,
                CEIL_Y,
                3.0,
                GROUND_Y - CEIL_Y,
                with_alpha(col, 0.16),
            );
            draw_ellipse(cx, cy, w + 14.0, h, 0.0, with_alpha(col, 0.22));
            draw_ellipse(cx, cy, w, h, 0.0, col);
            draw_ellipse(cx, cy, w - 7.0, h - 9.0, 0.0, theme.deep);
            draw_ellipse_lines(cx, cy, w, h, 0.0, 4.0, col);
            draw_ellipse_lines(cx, cy, w - 10.0, h - 14.0, 0.0, 1.5, with_alpha(col, 0.7));
            let label = k.portal_label();
            txt_c(app, label, cx, cy, 14.0, theme.deep);
        }
        ObjType::Finish => {
            let cx = o.cx;
            let top = CEIL_Y + 26.0;
            // Pulsing goal beam.
            let beam_h = (time * 5.0).sin().abs() * 14.0 + 6.0;
            draw_rectangle(cx - 2.0, top - beam_h, 4.0, beam_h, rgb(0xe9f6ff));
            draw_rectangle(
                cx - 7.0,
                top - beam_h - 8.0,
                14.0,
                8.0,
                with_alpha(rgb(0xffe45e), 0.75),
            );
            draw_rectangle(
                cx - 40.0,
                top,
                80.0,
                GROUND_Y - top,
                Color::new(1.0, 1.0, 1.0, 0.12),
            );
            draw_rectangle(cx - 4.0, top, 8.0, GROUND_Y - top, rgb(0xe9f6ff));
            let sq = 26.0;
            for row in 0..8 {
                for col in 0..3 {
                    let dark = (row + col) % 2 == 0;
                    draw_rectangle(
                        cx + 4.0 + col as f32 * sq,
                        top + row as f32 * sq,
                        sq,
                        sq,
                        if dark { rgb(0x101827) } else { rgb(0xf4fbff) },
                    );
                }
            }
            draw_arc(cx, top, 40, 52.0, 180.0, 5.0, 180.0, rgb(0xffe45e));
            txt_c(app, "GOAL", cx, top + 250.0, 14.0, rgb(0xffe45e));
        }
        ObjType::Decor => {
            // Purely cosmetic props placed by the bundled levels.
            let col = theme.accent;
            let base = o.y + TILE;
            match o.decor_kind {
                1 => {
                    // Crystal shard cluster.
                    let sway = (time * 0.8 + o.x * 0.01).sin() * 3.0;
                    draw_triangle(
                        vec2(o.x + 2.0, base),
                        vec2(o.x + 16.0 + sway, base - 58.0),
                        vec2(o.x + 24.0, base),
                        with_alpha(col, 0.16),
                    );
                    draw_triangle(
                        vec2(o.x + 16.0, base),
                        vec2(o.x + 28.0 + sway, base - 36.0),
                        vec2(o.x + 36.0, base),
                        with_alpha(col, 0.12),
                    );
                    draw_line(
                        o.x + 16.0,
                        base,
                        o.x + 16.0 + sway,
                        base - 58.0,
                        1.5,
                        with_alpha(col, 0.45),
                    );
                }
                2 => {
                    // Glowing ring.
                    let pulse = 1.0 + (time * 1.6 + o.x * 0.02).sin() * 0.08;
                    draw_circle_lines(o.x + 20.0, base - 34.0, 24.0 * pulse, 1.5, with_alpha(col, 0.28));
                    draw_circle_lines(o.x + 20.0, base - 34.0, 13.0 * pulse, 1.0, with_alpha(col, 0.2));
                    draw_circle(o.x + 20.0, base - 34.0, 3.0, with_alpha(col, 0.4));
                }
                _ => {
                    // Floating diamond.
                    let rot = time * 0.6 + o.x * 0.02;
                    let bob = (time * 1.2 + o.x * 0.03).sin() * 5.0;
                    let cy = base - 52.0 + bob;
                    rect_rot(o.x + 20.0, cy, 16.0, 16.0, rot, with_alpha(col, 0.14));
                    rect_rot_lines(o.x + 20.0, cy, 16.0, 16.0, rot, 1.5, with_alpha(col, 0.4));
                }
            }
        }
        _ => {}
    }
}

pub fn draw_world_objects(app: &App) {
    let Some(w) = &app.world else { return };
    let accent = w.color;
    let theme = w.theme;
    let vis = |x: f32| x > app.cam_x - 200.0 && x < app.cam_x + VW + 200.0;

    // Decorative props go first so they sit behind the gameplay layer.
    for o in &w.decor {
        if vis(o.x) {
            draw_object(app, o, accent, theme, &app.coins, app.practice);
        }
    }
    for o in &w.solids {
        if vis(obj_x(o)) {
            draw_object(app, o, accent, theme, &app.coins, app.practice);
        }
    }
    for o in &w.hazards {
        if vis(obj_x(o)) {
            draw_object(app, o, accent, theme, &app.coins, app.practice);
        }
    }
    for o in &w.coins {
        if vis(o.cx) {
            draw_object(app, o, accent, theme, &app.coins, app.practice);
        }
    }
    for o in &w.checks {
        if vis(o.cx) {
            draw_object(app, o, accent, theme, &app.coins, app.practice);
        }
    }
    for o in &w.orbs {
        if vis(o.cx) {
            draw_object(app, o, accent, theme, &app.coins, app.practice);
        }
    }
    for o in &w.pads {
        if vis(o.cx) {
            draw_object(app, o, accent, theme, &app.coins, app.practice);
        }
    }
    for o in &w.portals {
        if vis(o.cx) {
            draw_object(app, o, accent, theme, &app.coins, app.practice);
        }
    }
    if let Some(o) = &w.finish {
        draw_object(app, o, accent, theme, &app.coins, app.practice);
    }
}

pub fn draw_trail(app: &App) {
    let Some(p) = &app.player else { return };
    let col = p.mode.color();
    let n = p.trail.len();
    if n == 0 {
        return;
    }
    if p.mode == Mode::Wave {
        // A smooth, tapering zigzag line like the Geometry Dash wave trail.
        for i in 1..n {
            let a = (i as f32 / n as f32) * p.trail[i].life;
            if a <= 0.01 {
                continue;
            }
            let (x0, y0) = (p.trail[i - 1].x, p.trail[i - 1].y);
            let (x1, y1) = (p.trail[i].x, p.trail[i].y);
            let w = 1.0 + 4.0 * (i as f32 / n as f32);
            draw_line(x0, y0, x1, y1, w * 2.4, with_alpha(col, a * 0.22));
            draw_line(x0, y0, x1, y1, w, with_alpha(col, a));
            draw_line(x0, y0, x1, y1, w * 0.4, with_alpha(WHITE, a * 0.75));
        }
        return;
    }
    for (i, t) in p.trail.iter().enumerate() {
        let a = (i as f32 / n as f32) * t.life * 0.45;
        if a <= 0.01 {
            continue;
        }
        let s = p.r * (0.35 + 0.55 * (i as f32 / n as f32));
        draw_circle(t.x, t.y, s * 1.2, with_alpha(col, a * 0.4));
        rect_rot(t.x, t.y, s, s, t.rot, with_alpha(col, a));
    }
}

pub fn draw_player_shape(app: &App) {
    let Some(p) = &app.player else { return };
    let col = p.mode.color();
    let s = p.r;
    let rot = p.rot;
    let (x, y) = (p.x, p.y);

    // Player glow aura.
    draw_circle(x, y, s * 3.4, with_alpha(col, 0.10));
    draw_circle(x, y, s * 2.2, with_alpha(col, 0.22));
    draw_circle(x, y, s * 2.1, with_alpha(col, 0.16));

    match p.mode {
        Mode::Cube => {
            rect_rot(x, y, s * 2.0, s * 2.0, rot, col);
            rect_rot_lines(x, y, s * 2.0, s * 2.0, rot, 3.0, WHITE);
            rect_rot(x, y, s * 1.1, s * 1.1, rot, Color::new(0.02, 0.04, 0.08, 0.35));
            let e1 = rp(x, y, -s * 0.32, -s * 0.18, rot);
            let e2 = rp(x, y, s * 0.08, -s * 0.18, rot);
            rect_rot(e1.x, e1.y, s * 0.24, s * 0.24, rot, Color::new(1.0, 1.0, 1.0, 0.85));
            rect_rot(e2.x, e2.y, s * 0.24, s * 0.24, rot, Color::new(1.0, 1.0, 1.0, 0.85));
            let g = rp(x, y, -s * 0.42, -s * 0.74, rot);
            rect_rot(g.x, g.y, s * 0.9, s * 0.16, rot, Color::new(1.0, 1.0, 1.0, 0.22));
        }
        Mode::Robot => {
            rect_rot(x, y, s * 2.0, s * 1.65, rot, col);
            rect_rot_lines(x, y, s * 2.0, s * 1.65, rot, 3.0, WHITE);
            rect_rot(
                x,
                y - s * 0.19,
                s * 1.4,
                s * 0.62,
                rot,
                Color::new(0.02, 0.04, 0.08, 0.45),
            );
            let e1 = rp(x, y, -s * 0.35, -s * 0.32, rot);
            let e2 = rp(x, y, s * 0.12, -s * 0.32, rot);
            rect_rot(e1.x, e1.y, s * 0.22, s * 0.22, rot, WHITE);
            rect_rot(e2.x, e2.y, s * 0.22, s * 0.22, rot, WHITE);
            let l1 = rp(x, y, -s * 0.5, s * 0.8, rot);
            let l2 = rp(x, y, -s * 0.5, s * 1.2, rot);
            let l3 = rp(x, y, s * 0.5, s * 0.8, rot);
            let l4 = rp(x, y, s * 0.5, s * 1.2, rot);
            draw_line(l1.x, l1.y, l2.x, l2.y, 3.0, col);
            draw_line(l3.x, l3.y, l4.x, l4.y, 3.0, col);
        }
        Mode::Ship => {
            let raw = [
                (s * 1.35, 0.0),
                (-s * 0.8, -s * 0.8),
                (-s * 0.42, -s * 0.2),
                (-s * 0.95, 0.0),
                (-s * 0.42, s * 0.2),
                (-s * 0.8, s * 0.8),
            ];
            let pts: Vec<Vec2> = raw.iter().map(|(dx, dy)| rp(x, y, *dx, *dy, rot)).collect();
            poly_fill(&pts, col);
            poly_lines(&pts, 3.0, WHITE);
            let eye = rp(x, y, s * 0.55, 0.0, rot);
            draw_circle(eye.x, eye.y, s * 0.22, WHITE);
            if app.input.held {
                let flame = s * (1.0 + (app.time as f32 * 22.0).sin().abs() * 0.6);
                let a = rp(x, y, -s * 0.8, -s * 0.3, rot);
                let b = rp(x, y, -s * 0.8 - flame, 0.0, rot);
                let c = rp(x, y, -s * 0.8, s * 0.3, rot);
                draw_triangle(a, b, c, rgb(0xffe45e));
            }
        }
        Mode::Ball => {
            draw_circle(x, y, s, col);
            draw_circle_lines(x, y, s, 3.0, WHITE);
            draw_arc(
                x,
                y,
                20,
                s * 0.55,
                rot * 57.2958 + 20.0,
                4.0,
                120.0,
                Color::new(0.02, 0.06, 0.04, 0.6),
            );
            draw_arc(
                x,
                y,
                20,
                s * 0.55,
                rot * 57.2958 + 200.0,
                4.0,
                120.0,
                Color::new(0.02, 0.06, 0.04, 0.6),
            );
        }
        Mode::Ufo => {
            draw_ellipse(x, y + s * 0.2, s * 1.25, s * 0.55, 0.0, col);
            draw_ellipse_lines(x, y + s * 0.2, s * 1.25, s * 0.55, 0.0, 3.0, WHITE);
            draw_arc(x, y - s * 0.35, 20, s * 0.55, 180.0, 3.0, 180.0, WHITE);
            draw_ellipse(
                x,
                y + s * 0.1,
                s * 0.7,
                s * 0.2,
                0.0,
                with_alpha(col, 0.9),
            );
        }
        Mode::Wave => {
            // Geometry Dash style arrowhead pointing along the flight path.
            let tip = rp(x, y, s * 1.7, 0.0, rot);
            let back1 = rp(x, y, -s * 1.1, -s * 0.95, rot);
            let back2 = rp(x, y, -s * 1.1, s * 0.95, rot);
            let notch = rp(x, y, -s * 0.35, 0.0, rot);
            draw_triangle(tip, back1, notch, col);
            draw_triangle(tip, notch, back2, col);
            draw_line(tip.x, tip.y, back1.x, back1.y, 2.0, WHITE);
            draw_line(tip.x, tip.y, back2.x, back2.y, 2.0, WHITE);
            draw_line(back1.x, back1.y, notch.x, notch.y, 1.5, with_alpha(WHITE, 0.7));
            draw_line(notch.x, notch.y, back2.x, back2.y, 1.5, with_alpha(WHITE, 0.7));
            draw_circle(x, y, s * 0.42, WHITE);
        }
        Mode::Spider => {
            for dir in [-1.0f32, 1.0] {
                for k in [-1.0f32, 1.0] {
                    let a = rp(x, y, dir * s * 0.6, k * s * 0.1, rot);
                    let b = rp(x, y, dir * s * 1.25, k * s * 0.7, rot);
                    draw_line(a.x, a.y, b.x, b.y, 4.0, col);
                }
            }
            rect_rot(x, y, s * 1.5, s * 1.5, rot, col);
            rect_rot_lines(x, y, s * 1.5, s * 1.5, rot, 3.0, WHITE);
            let e1 = rp(x, y, -s * 0.35, -s * 0.28, rot);
            let e2 = rp(x, y, s * 0.12, -s * 0.28, rot);
            rect_rot(e1.x, e1.y, s * 0.24, s * 0.24, rot, WHITE);
            rect_rot(e2.x, e2.y, s * 0.24, s * 0.24, rot, WHITE);
        }
    }
}

fn draw_player_light(app: &App) {
    let Some(p) = &app.player else { return };
    let col = p.mode.color();
    let h = (GROUND_Y - p.y).max(0.0);
    let fade = (1.0 - h / 460.0).clamp(0.0, 1.0);
    if fade > 0.01 {
        draw_ellipse(
            p.x,
            GROUND_Y + 3.0,
            46.0 + h * 0.05,
            9.0,
            0.0,
            with_alpha(col, 0.16 * fade),
        );
        draw_ellipse(
            p.x,
            GROUND_Y + 3.0,
            28.0,
            5.0,
            0.0,
            with_alpha(col, 0.26 * fade),
        );
    }
    draw_circle(p.x, p.y, 54.0, with_alpha(col, 0.045));
}

pub fn draw_world_scene(app: &App) {
    draw_floor(app);
    draw_ceiling(app);
    draw_world_objects(app);
    draw_player_light(app);
    app.particles.draw();
    draw_trail(app);
    if app.state != State::Dead {
        draw_player_shape(app);
    }
}

/* ===================== HUD ===================== */

pub fn draw_hud(app: &App) {
    let Some(w) = &app.world else { return };

    let accent = w.color;
    txt(app, "GEOMETRY RUSH", 18.0, 24.0, 12.0, with_alpha(WHITE, 0.5));
    txt(app, &w.name.to_uppercase(), 18.0, 46.0, 20.0, accent);
    txt(
        app,
        &format!("ATTEMPT {}", app.attempts),
        18.0,
        66.0,
        13.0,
        with_alpha(WHITE, 0.72),
    );
    if let Some(p) = &app.player {
        txt(app, p.mode.label(), 18.0, 86.0, 13.0, with_alpha(accent, 0.9));
    }
    if app.practice {
        txt(app, "PRACTICE", 18.0, 106.0, 13.0, rgb(0x58ff9a));
    }

    let pct = (app.percent() * 100.0).floor() as i32;
    txt_r(app, &format!("{}%", pct), 942.0, 24.0, 20.0, WHITE);
    txt_r(
        app,
        &format!("COINS {} / {}", app.coins.len(), w.total_coins),
        942.0,
        46.0,
        13.0,
        rgb(0xffe45e),
    );
    txt_r(
        app,
        &format!("TIME {:.1}s", app.run_time),
        942.0,
        66.0,
        13.0,
        with_alpha(WHITE, 0.72),
    );
    txt_r(app, "P PAUSE  -  R RESTART", 942.0, 86.0, 11.0, with_alpha(WHITE, 0.4));
    txt_r(
        app,
        &format!(
            "TRACK  {}",
            crate::audio::MusicKind::for_theme(w.theme_index).title()
        ),
        942.0,
        104.0,
        10.0,
        with_alpha(accent, 0.6),
    );

    // Progress bar.
    let (x, y, w_bar, h) = (330.0, 18.0, 300.0, 8.0);
    let prog = if app.state == State::Complete {
        1.0
    } else {
        app.percent()
    };
    draw_rectangle(x - 3.0, y - 3.0, w_bar + 6.0, h + 6.0, Color::new(0.02, 0.03, 0.07, 0.72));
    draw_rectangle(x, y, w_bar, h, Color::new(1.0, 1.0, 1.0, 0.13));
    if prog > 0.0 {
        draw_rectangle(x, y, (w_bar * prog).max(3.0), h, accent);
    }
    for c in &w.checks {
        let t = (c.cx - w.spawn_x) / (w.finish_x - w.spawn_x);
        if !(0.0..=1.0).contains(&t) {
            continue;
        }
        draw_rectangle(
            x + w_bar * t - 1.0,
            y - 3.0,
            2.0,
            h + 6.0,
            Color::new(1.0, 1.0, 1.0, 0.45),
        );
    }
    for c in &w.coins {
        let t = (c.cx - w.spawn_x) / (w.finish_x - w.spawn_x);
        if !(0.0..=1.0).contains(&t) {
            continue;
        }
        let col = if app.coins.contains(&c.id) {
            rgb(0xffe45e)
        } else {
            with_alpha(rgb(0xffe45e), 0.35)
        };
        draw_circle(x + w_bar * t, y + h + 7.0, 2.6, col);
    }
    let mx = x + w_bar * prog;
    draw_triangle(
        vec2(mx, y - 5.0),
        vec2(mx - 4.0, y - 11.0),
        vec2(mx + 4.0, y - 11.0),
        WHITE,
    );
}

pub fn draw_flash(app: &App) {
    if app.flash <= 0.01 {
        return;
    }
    draw_rectangle(
        0.0,
        0.0,
        VW,
        VH,
        with_alpha(app.flash_color, app.flash * 0.55),
    );
}

pub fn draw_vignette(app: &App) {
    let t = app.time as f32;
    let base = 0.024 + 0.006 * (t * 1.4).sin().abs();
    let layers = 20usize;
    let max_depth = 200.0f32;
    for i in 0..layers {
        let depth = max_depth * (1.0 - i as f32 / layers as f32);
        let a = base;
        let c = Color::new(0.0, 0.0, 0.0, a);
        let half = depth * 0.55;
        draw_rectangle(0.0, 0.0, VW, half, c);
        draw_rectangle(0.0, VH - half, VW, half, c);
        draw_rectangle(0.0, 0.0, depth, VH, c);
        draw_rectangle(VW - depth, 0.0, depth, VH, c);
    }
}

pub fn draw_speed_lines(app: &App) {
    let Some(p) = &app.player else { return };
    if app.state != State::Playing || p.dash <= 0.0 {
        return;
    }
    let t = app.time as f32;
    for i in 0..12 {
        let y = 70.0 + i as f32 * 35.0;
        let x = (t * 1400.0 + i as f32 * 97.0) % (VW + 200.0) - 100.0;
        draw_line(x, y, x + 80.0, y, 2.0, Color::new(1.0, 1.0, 1.0, 0.18));
    }
}

/* ===================== EDITOR CANVAS ===================== */

pub fn draw_editor_scene(
    app: &App,
    gaps: &[i32],
    objects: &[crate::levels::ObjDef],
    finish: Option<&crate::levels::ObjDef>,
) {
    let theme = THEMES[4];
    let cam = app.editor.cam_x;

    let start_x = (cam / TILE).floor() * TILE;
    let mut x = start_x;
    while x < cam + VW + TILE {
        draw_line(x, 0.0, x, VH, 1.0, Color::new(0.55, 0.78, 1.0, 0.09));
        x += TILE;
    }
    let mut y = 0.0;
    while y < VH {
        draw_line(start_x, y, cam + VW, y, 1.0, Color::new(0.55, 0.78, 1.0, 0.09));
        y += TILE;
    }

    // Ground with gaps.
    let mut segs: Vec<(i32, i32)> = Vec::new();
    let mut cursor = 0i32;
    for g in gaps {
        if *g > cursor {
            segs.push((cursor, *g));
        }
        cursor = (*g + 1).max(cursor);
    }
    segs.push((cursor, cursor + 400));
    for (a, b) in segs {
        let x0 = a as f32 * TILE;
        let x1 = b as f32 * TILE;
        draw_rectangle(x0, GROUND_Y, x1 - x0, VH - GROUND_Y, theme.floor);
        draw_rectangle(x0, GROUND_Y - 2.0, x1 - x0, 3.0, theme.accent);
        draw_rectangle(x0, GROUND_Y + 4.0, x1 - x0, 10.0, with_alpha(theme.accent, 0.12));
    }
    draw_rectangle(cam - 20.0, -20.0, VW + 40.0, CEIL_Y + 20.0, theme.floor);
    draw_rectangle(cam - 20.0, CEIL_Y - 2.0, VW + 40.0, 3.0, theme.accent);

    // Spawn marker.
    draw_rectangle_lines(100.0, GROUND_Y - 60.0, 40.0, 60.0, 2.0, with_alpha(rgb(0x38e8ff), 0.7));
    txt_c(app, "START", 120.0, GROUND_Y - 74.0, 11.0, rgb(0x38e8ff));

    let accent = rgb(0x38e8ff);
    let coins = HashSet::new();
    for raw in objects {
        let o = crate::world::make_obj(raw, 0);
        if (o.cx > cam - 200.0 && o.cx < cam + VW + 200.0)
            || (o.x + o.w > cam - 200.0 && o.x < cam + VW + 200.0)
        {
            draw_object(app, &o, accent, theme, &coins, true);
        }
    }
    if let Some(f) = finish {
        let o = crate::world::make_obj(f, 0);
        draw_object(app, &o, accent, theme, &coins, true);
    }

    // Hover tile.
    if app.mouse.y > 48.0 && !crate::editor::point_in_rect(app.mouse, crate::editor::palette_rect()) {
        let wx = app.mouse.x + cam;
        let tx = (wx / TILE).floor();
        let ty = (app.mouse.y / TILE).floor();
        draw_rectangle(
            tx * TILE,
            ty * TILE,
            TILE,
            TILE,
            with_alpha(rgb(0xffe45e), 0.12),
        );
        draw_rectangle_lines(tx * TILE, ty * TILE, TILE, TILE, 2.0, rgb(0xffe45e));
    }
}
