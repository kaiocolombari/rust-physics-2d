use macroquad::prelude::*;
use std::collections::VecDeque;
use super::Simulation;

struct PendulumState {
    theta1: f32,
    theta2: f32,
    omega1: f32,
    omega2: f32,
    color: Color,
    trail: VecDeque<Vec2>,
}

pub struct DoublePendulumSim {
    pendulums: Vec<PendulumState>,
    l1: f32,
    l2: f32,
    m1: f32,
    m2: f32,
    g: f32,
}

impl DoublePendulumSim {
    pub fn new() -> Self {
        let mut sim = Self {
            pendulums: Vec::new(),
            l1: 145.0,
            l2: 145.0,
            m1: 12.0,
            m2: 12.0,
            g: 980.0,
        };
        sim.reset();
        sim
    }

    fn derivatives(&self, t1: f32, t2: f32, w1: f32, w2: f32) -> (f32, f32, f32, f32) {
        let delta = t1 - t2;
        let den = 2.0 * self.m1 + self.m2 - self.m2 * (2.0 * delta).cos();

        let num1 = -self.g * (2.0 * self.m1 + self.m2) * t1.sin()
            - self.m2 * self.g * (t1 - 2.0 * t2).sin()
            - 2.0 * delta.sin() * self.m2 * (w2 * w2 * self.l2 + w1 * w1 * self.l1 * delta.cos());

        let alpha1 = num1 / (self.l1 * den);

        let num2 = 2.0
            * delta.sin()
            * (w1 * w1 * self.l1 * (self.m1 + self.m2)
                + self.g * (self.m1 + self.m2) * t1.cos()
                + w2 * w2 * self.l2 * self.m2 * delta.cos());

        let alpha2 = num2 / (self.l2 * den);

        (w1, w2, alpha1, alpha2)
    }

    fn step_rk4(&self, p: &mut PendulumState, dt: f32) {
        let (t1, t2, w1, w2) = (p.theta1, p.theta2, p.omega1, p.omega2);

        let k1 = self.derivatives(t1, t2, w1, w2);
        let k2 = self.derivatives(
            t1 + 0.5 * dt * k1.0,
            t2 + 0.5 * dt * k1.1,
            w1 + 0.5 * dt * k1.2,
            w2 + 0.5 * dt * k1.3,
        );
        let k3 = self.derivatives(
            t1 + 0.5 * dt * k2.0,
            t2 + 0.5 * dt * k2.1,
            w1 + 0.5 * dt * k2.2,
            w2 + 0.5 * dt * k2.3,
        );
        let k4 = self.derivatives(
            t1 + dt * k3.0,
            t2 + dt * k3.1,
            w1 + dt * k3.2,
            w2 + dt * k3.3,
        );

        p.theta1 += (dt / 6.0) * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0);
        p.theta2 += (dt / 6.0) * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1);
        p.omega1 += (dt / 6.0) * (k1.2 + 2.0 * k2.2 + 2.0 * k3.2 + k4.2);
        p.omega2 += (dt / 6.0) * (k1.3 + 2.0 * k2.3 + 2.0 * k3.3 + k4.3);
    }
}

impl Simulation for DoublePendulumSim {
    fn title(&self) -> &str {
        "Pendulo Duplo Caotico (Integrador RK4)"
    }

    fn controls_hint(&self) -> &str {
        "3 pendulos com diferenca inicial de 0.001 rad (Caos)"
    }

    fn metrics_text(&self) -> String {
        "Metodo: Runge-Kutta 4a Ordem | L1=L2=145px".to_string()
    }

    fn reset(&mut self) {
        self.pendulums.clear();
        let configs = [
            (2.2, 2.2, SKYBLUE),
            (2.201, 2.2, GREEN),
            (2.202, 2.2, Color::from_rgba(244, 63, 94, 255)),
        ];

        for (t1, t2, color) in configs {
            self.pendulums.push(PendulumState {
                theta1: t1,
                theta2: t2,
                omega1: 0.0,
                omega2: 0.0,
                color,
                trail: VecDeque::with_capacity(140),
            });
        }
    }

    fn handle_input(&mut self) {}

    fn update(&mut self, dt: f32) {
        let origin = vec2(screen_width() * 0.55, 290.0);
        let substeps = 4;
        let sub_dt = dt / substeps as f32;

        for idx in 0..self.pendulums.len() {
            for _ in 0..substeps {
                let mut p = std::mem::replace(
                    &mut self.pendulums[idx],
                    PendulumState {
                        theta1: 0.0,
                        theta2: 0.0,
                        omega1: 0.0,
                        omega2: 0.0,
                        color: WHITE,
                        trail: VecDeque::new(),
                    },
                );
                self.step_rk4(&mut p, sub_dt);
                self.pendulums[idx] = p;
            }

            let p = &mut self.pendulums[idx];
            let x1 = origin.x + self.l1 * p.theta1.sin();
            let y1 = origin.y + self.l1 * p.theta1.cos();
            let x2 = x1 + self.l2 * p.theta2.sin();
            let y2 = y1 + self.l2 * p.theta2.cos();

            if p.trail.len() >= 140 {
                p.trail.pop_front();
            }
            p.trail.push_back(vec2(x2, y2));
        }
    }

    fn draw(&self) {
        let origin = vec2(screen_width() * 0.55, 290.0);
        draw_circle(origin.x, origin.y, 6.0, WHITE);

        for p in &self.pendulums {
            for i in 1..p.trail.len() {
                let alpha = i as f32 / p.trail.len() as f32;
                let mut c = p.color;
                c.a = alpha * 0.6;
                draw_line(p.trail[i - 1].x, p.trail[i - 1].y, p.trail[i].x, p.trail[i].y, 2.0, c);
            }

            let x1 = origin.x + self.l1 * p.theta1.sin();
            let y1 = origin.y + self.l1 * p.theta1.cos();
            let x2 = x1 + self.l2 * p.theta2.sin();
            let y2 = y1 + self.l2 * p.theta2.cos();

            draw_line(origin.x, origin.y, x1, y1, 2.5, LIGHTGRAY);
            draw_line(x1, y1, x2, y2, 2.5, LIGHTGRAY);
            draw_circle(x1, y1, 8.0, p.color);
            draw_circle(x2, y2, 10.0, p.color);
        }
    }
}
