use macroquad::prelude::*;
use macroquad::rand::gen_range;
use super::Simulation;

struct Ball {
    pos: Vec2,
    vel: Vec2,
    radius: f32,
    mass: f32,
    color: Color,
}

pub struct ElasticParticlesSim {
    balls: Vec<Ball>,
}

impl ElasticParticlesSim {
    pub fn new() -> Self {
        let mut sim = Self { balls: Vec::new() };
        sim.reset();
        sim
    }

    fn total_kinetic_energy(&self) -> f32 {
        self.balls
            .iter()
            .map(|b| 0.5 * b.mass * b.vel.length_squared())
            .sum()
    }
}

impl Simulation for ElasticParticlesSim {
    fn title(&self) -> &str {
        "Colisao Elastica & Gas Ideal 2D"
    }

    fn controls_hint(&self) -> &str {
        "Clique: Adicionar particula | Cima/Baixo: Temperatura"
    }

    fn metrics_text(&self) -> String {
        format!(
            "Particulas: {} | Energia Cinetica Total: {:.0}",
            self.balls.len(),
            self.total_kinetic_energy() / 1000.0
        )
    }

    fn reset(&mut self) {
        self.balls.clear();
        let w = screen_width().max(800.0);
        let h = screen_height().max(600.0);

        for i in 0..45 {
            let radius = if i < 5 { 18.0 } else { 9.0 };
            let mass = radius * radius;
            let angle = gen_range(0.0, std::f32::consts::TAU);
            let speed = gen_range(90.0, 220.0);
            let color = if i < 5 {
                Color::from_rgba(244, 63, 94, 255)
            } else {
                Color::from_rgba(56, 189, 248, 255)
            };

            self.balls.push(Ball {
                pos: vec2(gen_range(80.0, w - 80.0), gen_range(210.0, h - 60.0)),
                vel: vec2(angle.cos(), angle.sin()) * speed,
                radius,
                mass,
                color,
            });
        }
    }

    fn handle_input(&mut self) {
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if my > 190.0 {
                let angle = gen_range(0.0, std::f32::consts::TAU);
                self.balls.push(Ball {
                    pos: vec2(mx, my),
                    vel: vec2(angle.cos(), angle.sin()) * 200.0,
                    radius: 12.0,
                    mass: 144.0,
                    color: YELLOW,
                });
            }
        }

        if is_key_pressed(KeyCode::Up) {
            for b in &mut self.balls {
                b.vel *= 1.15;
            }
        }
        if is_key_pressed(KeyCode::Down) {
            for b in &mut self.balls {
                b.vel *= 0.85;
            }
        }
    }

    fn update(&mut self, dt: f32) {
        let min_x = 20.0;
        let max_x = screen_width() - 20.0;
        let min_y = 195.0;
        let max_y = screen_height() - 20.0;

        for b in &mut self.balls {
            b.pos += b.vel * dt;

            if b.pos.x - b.radius < min_x {
                b.pos.x = min_x + b.radius;
                b.vel.x = b.vel.x.abs();
            } else if b.pos.x + b.radius > max_x {
                b.pos.x = max_x - b.radius;
                b.vel.x = -b.vel.x.abs();
            }

            if b.pos.y - b.radius < min_y {
                b.pos.y = min_y + b.radius;
                b.vel.y = b.vel.y.abs();
            } else if b.pos.y + b.radius > max_y {
                b.pos.y = max_y - b.radius;
                b.vel.y = -b.vel.y.abs();
            }
        }

        // Colisao elastica par-a-par
        let len = self.balls.len();
        for i in 0..len {
            for j in (i + 1)..len {
                let delta = self.balls[j].pos - self.balls[i].pos;
                let dist = delta.length();
                let min_dist = self.balls[i].radius + self.balls[j].radius;

                if dist > 0.0 && dist < min_dist {
                    let normal = delta / dist;
                    let overlap = 0.5 * (min_dist - dist);

                    self.balls[i].pos -= normal * overlap;
                    self.balls[j].pos += normal * overlap;

                    let rel_vel = self.balls[j].vel - self.balls[i].vel;
                    let vel_along_normal = rel_vel.dot(normal);

                    if vel_along_normal < 0.0 {
                        let m1 = self.balls[i].mass;
                        let m2 = self.balls[j].mass;
                        let impulse = -(2.0 * vel_along_normal) / (1.0 / m1 + 1.0 / m2);

                        let impulse_vec = normal * impulse;
                        self.balls[i].vel -= impulse_vec / m1;
                        self.balls[j].vel += impulse_vec / m2;
                    }
                }
            }
        }
    }

    fn draw(&self) {
        draw_rectangle_lines(
            20.0,
            195.0,
            screen_width() - 40.0,
            screen_height() - 215.0,
            2.0,
            Color::from_rgba(71, 85, 105, 255),
        );

        for b in &self.balls {
            draw_circle(b.pos.x, b.pos.y, b.radius, b.color);
        }
    }
}
