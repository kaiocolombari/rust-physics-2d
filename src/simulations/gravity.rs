use macroquad::prelude::*;
use std::collections::VecDeque;
use super::Simulation;

struct Body {
    pos: Vec2,
    vel: Vec2,
    mass: f32,
    radius: f32,
    color: Color,
    trail: VecDeque<Vec2>,
}

pub struct NBodyGravitySim {
    bodies: Vec<Body>,
    drag_start: Option<Vec2>,
}

impl NBodyGravitySim {
    pub fn new() -> Self {
        let mut sim = Self {
            bodies: Vec::new(),
            drag_start: None,
        };
        sim.reset();
        sim
    }
}

impl Simulation for NBodyGravitySim {
    fn title(&self) -> &str {
        "Gravitacao N-Corpos (Sistema Orbital)"
    }

    fn controls_hint(&self) -> &str {
        "Clique e arraste: Lancar novo planeta em orbita"
    }

    fn metrics_text(&self) -> String {
        format!("Corpos celestes ativos: {} | G = 450.0", self.bodies.len())
    }

    fn reset(&mut self) {
        self.bodies.clear();
        let cx = screen_width().max(900.0) * 0.55;
        let cy = screen_height().max(700.0) * 0.55;

        // Estrela central massiva
        self.bodies.push(Body {
            pos: vec2(cx, cy),
            vel: Vec2::ZERO,
            mass: 1600.0,
            radius: 20.0,
            color: YELLOW,
            trail: VecDeque::new(),
        });

        // Planetas em orbita circular aproximada: v = sqrt(G * M / r)
        let g = 450.0_f32;
        let orbits = [
            (110.0, 12.0, 6.0, SKYBLUE),
            (180.0, 22.0, 8.0, GREEN),
            (260.0, 16.0, 7.0, ORANGE),
        ];

        for (r, m, rad, color) in orbits {
            let speed = (g * 1600.0 / r).sqrt();
            self.bodies.push(Body {
                pos: vec2(cx + r, cy),
                vel: vec2(0.0, speed),
                mass: m,
                radius: rad,
                color,
                trail: VecDeque::with_capacity(120),
            });
        }
    }

    fn handle_input(&mut self) {
        let mouse = vec2(mouse_position().0, mouse_position().1);

        if is_mouse_button_pressed(MouseButton::Left) && mouse.y > 190.0 {
            self.drag_start = Some(mouse);
        }

        if is_mouse_button_released(MouseButton::Left) {
            if let Some(start) = self.drag_start.take() {
                let vel = (start - mouse) * 1.8;
                self.bodies.push(Body {
                    pos: start,
                    vel,
                    mass: 18.0,
                    radius: 7.0,
                    color: PINK,
                    trail: VecDeque::with_capacity(120),
                });
            }
        }
    }

    fn update(&mut self, dt: f32) {
        let g = 450.0;
        let softening = 25.0; // Evita divisao por zero em encontros proximos
        let n = self.bodies.len();
        let mut accels = vec![Vec2::ZERO; n];

        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                let diff = self.bodies[j].pos - self.bodies[i].pos;
                let dist_sq = diff.length_squared() + softening;
                let force_mag = g * self.bodies[j].mass / dist_sq;
                accels[i] += diff.normalize_or_zero() * force_mag;
            }
        }

        for i in 0..n {
            self.bodies[i].vel += accels[i] * dt;
            let new_pos = self.bodies[i].pos + self.bodies[i].vel * dt;
            self.bodies[i].pos = new_pos;

            if self.bodies[i].mass < 500.0 {
                if self.bodies[i].trail.len() >= 120 {
                    self.bodies[i].trail.pop_front();
                }
                self.bodies[i].trail.push_back(new_pos);
            }
        }
    }

    fn draw(&self) {
        for b in &self.bodies {
            for i in 1..b.trail.len() {
                let alpha = i as f32 / b.trail.len() as f32;
                let mut c = b.color;
                c.a = alpha * 0.55;
                draw_line(b.trail[i - 1].x, b.trail[i - 1].y, b.trail[i].x, b.trail[i].y, 1.5, c);
            }
            draw_circle(b.pos.x, b.pos.y, b.radius, b.color);
        }

        if let Some(start) = self.drag_start {
            let (mx, my) = mouse_position();
            draw_circle(start.x, start.y, 7.0, PINK);
            draw_line(start.x, start.y, mx, my, 2.0, WHITE);
        }
    }
}
