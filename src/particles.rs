//! Pooled particle system (squares + circles with gravity and drag).
use crate::consts::with_alpha;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

#[derive(Clone, Copy)]
struct Particle {
    active: bool,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max: f32,
    size: f32,
    color: Color,
    grav: f32,
    drag: f32,
    shape: i32,
    rot: f32,
    vr: f32,
    alpha: f32,
}

impl Default for Particle {
    fn default() -> Self {
        Self {
            active: false,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            life: 0.0,
            max: 1.0,
            size: 4.0,
            color: WHITE,
            grav: 0.0,
            drag: 0.98,
            shape: 0,
            rot: 0.0,
            vr: 0.0,
            alpha: 1.0,
        }
    }
}

pub struct Particles {
    pool: Vec<Particle>,
    cursor: usize,
    pub scale: f32,
}

impl Particles {
    pub fn new(max: usize) -> Self {
        Self {
            pool: vec![Particle::default(); max],
            cursor: 0,
            scale: 1.0,
        }
    }

    pub fn clear(&mut self) {
        for p in &mut self.pool {
            p.active = false;
        }
    }

    fn spawn(
        &mut self,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        life: f32,
        size: f32,
        color: Color,
        grav: f32,
        drag: f32,
        shape: i32,
        alpha: f32,
    ) {
        let idx = self.cursor;
        self.cursor = (self.cursor + 1) % self.pool.len();
        let p = &mut self.pool[idx];
        p.active = true;
        p.x = x;
        p.y = y;
        p.vx = vx;
        p.vy = vy;
        p.life = life;
        p.max = life;
        p.size = size;
        p.color = color;
        p.grav = grav;
        p.drag = drag;
        p.shape = shape;
        p.rot = 0.0;
        p.vr = gen_range(-8.0, 8.0);
        p.alpha = alpha;
    }

    pub fn burst(
        &mut self,
        x: f32,
        y: f32,
        count: i32,
        color: Color,
        speed: f32,
        size: f32,
        life: f32,
        grav: f32,
    ) {
        self.burst_opts(
            x,
            y,
            count,
            &[color],
            speed,
            size,
            life,
            grav,
            0,
            None,
            1.0,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn burst_opts(
        &mut self,
        x: f32,
        y: f32,
        count: i32,
        colors: &[Color],
        speed: f32,
        size: f32,
        life: f32,
        grav: f32,
        shape: i32,
        angle: Option<f32>,
        alpha: f32,
    ) {
        let count = ((count as f32) * self.scale).round().max(1.0) as i32;
        for i in 0..count {
            let a = match angle {
                Some(base) => base + gen_range(-std::f32::consts::PI, std::f32::consts::PI),
                None => gen_range(0.0, std::f32::consts::TAU),
            };
            let sp = if speed > 0.0 {
                gen_range(speed * 0.25, speed)
            } else {
                gen_range(60.0, 300.0)
            };
            let col = if colors.is_empty() {
                WHITE
            } else {
                colors[i as usize % colors.len()]
            };
            self.spawn(
                x,
                y,
                a.cos() * sp,
                a.sin() * sp,
                gen_range(life * 0.5, life),
                gen_range(size * 0.5, size),
                col,
                grav,
                0.985,
                shape,
                alpha,
            );
        }
    }

    /// Directional burst used for landing / jump dust.
    #[allow(clippy::too_many_arguments)]
    pub fn burst_cone(
        &mut self,
        x: f32,
        y: f32,
        count: i32,
        color: Color,
        speed: f32,
        size: f32,
        life: f32,
        grav: f32,
        angle: f32,
        spread: f32,
    ) {
        let count = ((count as f32) * self.scale).round().max(1.0) as i32;
        for _ in 0..count {
            let a = angle + gen_range(-spread, spread);
            let sp = gen_range(speed * 0.25, speed);
            self.spawn(
                x,
                y,
                a.cos() * sp,
                a.sin() * sp,
                gen_range(life * 0.5, life),
                gen_range(size * 0.5, size),
                color,
                grav,
                0.985,
                0,
                1.0,
            );
        }
    }

    pub fn explosion(&mut self, x: f32, y: f32, color: Color) {
        self.burst_opts(
            x,
            y,
            26,
            &[color, WHITE, crate::consts::rgb(0xffe45e)],
            520.0,
            9.0,
            0.85,
            500.0,
            0,
            None,
            1.0,
        );
        self.burst_opts(
            x,
            y,
            18,
            &[color, WHITE],
            260.0,
            5.0,
            1.2,
            120.0,
            1,
            None,
            1.0,
        );
    }

    pub fn update(&mut self, dt: f32) {
        for p in &mut self.pool {
            if !p.active {
                continue;
            }
            p.life -= dt;
            if p.life <= 0.0 {
                p.active = false;
                continue;
            }
            p.vy += p.grav * dt;
            p.vx *= p.drag;
            p.vy *= p.drag;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.rot += p.vr * dt;
        }
    }

    pub fn draw(&self) {
        for p in &self.pool {
            if !p.active {
                continue;
            }
            let t = (p.life / p.max).clamp(0.0, 1.0);
            let col = with_alpha(p.color, t * p.alpha);
            if p.shape == 1 {
                draw_circle(p.x, p.y, p.size * t + 0.5, col);
            } else {
                let s = p.size * (0.4 + t * 0.6);
                // Small rotated squares are drawn as a cheap diamond/quad.
                let (sn, cs) = p.rot.sin_cos();
                let hw = s * 0.5;
                let pts = [
                    vec2(p.x + (-hw * cs - -hw * sn), p.y + (-hw * sn + -hw * cs)),
                    vec2(p.x + (hw * cs - -hw * sn), p.y + (hw * sn + -hw * cs)),
                    vec2(p.x + (hw * cs - hw * sn), p.y + (hw * sn + hw * cs)),
                    vec2(p.x + (-hw * cs - hw * sn), p.y + (-hw * sn + hw * cs)),
                ];
                draw_triangle(pts[0], pts[1], pts[2], col);
                draw_triangle(pts[0], pts[2], pts[3], col);
            }
        }
    }
}
