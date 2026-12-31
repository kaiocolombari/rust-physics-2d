use macroquad::prelude::*;
use super::Simulation;

struct Atom {
    pos: Vec2,
    vel: Vec2,
    acc: Vec2,
}

pub struct LennardJonesSim {
    atoms: Vec<Atom>,
    sigma: f32,
    epsilon: f32,
}

impl LennardJonesSim {
    pub fn new() -> Self {
        let mut sim = Self {
            atoms: Vec::new(),
            sigma: 26.0,
            epsilon: 1400.0,
        };
        sim.reset();
        sim
    }
}

impl Simulation for LennardJonesSim {
    fn title(&self) -> &str {
        "Dinamica Molecular (Lennard-Jones)"
    }

    fn controls_hint(&self) -> &str {
        "Cima/Baixo: Aquecer/Resfriar sistema (Cristal <-> Gas)"
    }

    fn metrics_text(&self) -> String {
        let avg_speed: f32 =
            self.atoms.iter().map(|a| a.vel.length()).sum::<f32>() / self.atoms.len().max(1) as f32;
        format!("Atomos: {} | Velocidade Media: {:.1} px/s", self.atoms.len(), avg_speed)
    }

    fn reset(&mut self) {
        self.atoms.clear();
        let cols = 10;
        let rows = 8;
        let spacing = self.sigma * 1.12;
        let start_x = 320.0;
        let start_y = 260.0;

        for r in 0..rows {
            for c in 0..cols {
                let offset = if r % 2 == 0 { 0.0 } else { spacing * 0.5 };
                self.atoms.push(Atom {
                    pos: vec2(start_x + c as f32 * spacing + offset, start_y + r as f32 * spacing * 0.88),
                    vel: Vec2::ZERO,
                    acc: Vec2::ZERO,
                });
            }
        }
    }

    fn handle_input(&mut self) {
        if is_key_pressed(KeyCode::Up) {
            for a in &mut self.atoms {
                a.vel *= 1.35;
                if a.vel.length() < 15.0 {
                    a.vel += vec2(25.0, -20.0);
                }
            }
        }
        if is_key_pressed(KeyCode::Down) {
            for a in &mut self.atoms {
                a.vel *= 0.65;
            }
        }
    }

    fn update(&mut self, dt: f32) {
        let substeps = 4;
        let sub_dt = dt / substeps as f32;
        let cutoff = self.sigma * 2.5;
        let min_x = 40.0;
        let max_x = screen_width() - 40.0;
        let min_y = 200.0;
        let max_y = screen_height() - 30.0;

        for _ in 0..substeps {
            let n = self.atoms.len();
            for a in &mut self.atoms {
                a.acc = Vec2::ZERO;
            }

            // Forca de Lennard-Jones: F(r) = 24 * eps / r * [2*(sigma/r)^12 - (sigma/r)^6]
            for i in 0..n {
                for j in (i + 1)..n {
                    let delta = self.atoms[i].pos - self.atoms[j].pos;
                    let dist = delta.length().max(self.sigma * 0.78);

                    if dist < cutoff {
                        let sr = self.sigma / dist;
                        let sr6 = sr.powi(6);
                        let sr12 = sr6 * sr6;
                        let force_mag = (24.0 * self.epsilon / dist) * (2.0 * sr12 - sr6);
                        let force_vec = (delta / dist) * force_mag;

                        self.atoms[i].acc += force_vec;
                        self.atoms[j].acc -= force_vec;
                    }
                }
            }

            for a in &mut self.atoms {
                a.vel += a.acc * sub_dt;
                a.vel *= 0.9992; // Leve amortecimento para estabilidade numerica
                a.pos += a.vel * sub_dt;

                if a.pos.x < min_x { a.pos.x = min_x; a.vel.x = a.vel.x.abs(); }
                if a.pos.x > max_x { a.pos.x = max_x; a.vel.x = -a.vel.x.abs(); }
                if a.pos.y < min_y { a.pos.y = min_y; a.vel.y = a.vel.y.abs(); }
                if a.pos.y > max_y { a.pos.y = max_y; a.vel.y = -a.vel.y.abs(); }
            }
        }
    }

    fn draw(&self) {
        draw_rectangle_lines(
            40.0,
            200.0,
            screen_width() - 80.0,
            screen_height() - 230.0,
            2.0,
            Color::from_rgba(71, 85, 105, 255),
        );

        for a in &self.atoms {
            let speed_ratio = (a.vel.length() / 160.0).clamp(0.0, 1.0);
            let color = Color::new(0.2 + 0.8 * speed_ratio, 0.7 - 0.4 * speed_ratio, 1.0 - 0.7 * speed_ratio, 1.0);
            draw_circle(a.pos.x, a.pos.y, 9.0, color);
        }
    }
}
