use macroquad::prelude::*;
use macroquad::rand::gen_range;
use super::Simulation;

struct Nucleus {
    pos: Vec2,
    decayed: bool,
    flash_timer: f32,
}

struct RadiationParticle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
}

pub struct RadioactiveDecaySim {
    nuclei: Vec<Nucleus>,
    particles: Vec<RadiationParticle>,
    lambda: f32,
    elapsed: f32,
    history_empirical: Vec<(f32, f32)>,
    sample_timer: f32,
}

impl RadioactiveDecaySim {
    pub fn new() -> Self {
        let mut sim = Self {
            nuclei: Vec::new(),
            particles: Vec::new(),
            lambda: 0.18,
            elapsed: 0.0,
            history_empirical: Vec::new(),
            sample_timer: 0.0,
        };
        sim.reset();
        sim
    }

    fn active_count(&self) -> usize {
        self.nuclei.iter().filter(|n| !n.decayed).count()
    }
}

impl Simulation for RadioactiveDecaySim {
    fn title(&self) -> &str {
        "Decaimento Radioativo (Monte Carlo)"
    }

    fn controls_hint(&self) -> &str {
        "Setas Cima/Baixo: Ajustar constante lambda"
    }

    fn metrics_text(&self) -> String {
        let active = self.active_count();
        let total = self.nuclei.len();
        let half_life = 2.0_f32.ln() / self.lambda;
        format!(
            "Ativos: {}/{} | Lambda: {:.2}/s | T1/2: {:.2}s",
            active, total, self.lambda, half_life
        )
    }

    fn reset(&mut self) {
        self.nuclei.clear();
        self.particles.clear();
        self.elapsed = 0.0;
        self.sample_timer = 0.0;
        self.history_empirical.clear();

        let cols = 25;
        let rows = 18;
        let spacing = 22.0;
        let start_x = 60.0;
        let start_y = 210.0;

        for r in 0..rows {
            for c in 0..cols {
                self.nuclei.push(Nucleus {
                    pos: vec2(start_x + c as f32 * spacing, start_y + r as f32 * spacing),
                    decayed: false,
                    flash_timer: 0.0,
                });
            }
        }
        self.history_empirical.push((0.0, 1.0));
    }

    fn handle_input(&mut self) {
        if is_key_pressed(KeyCode::Up) {
            self.lambda = (self.lambda + 0.03).min(1.5);
        }
        if is_key_pressed(KeyCode::Down) {
            self.lambda = (self.lambda - 0.03).max(0.03);
        }
    }

    fn update(&mut self, dt: f32) {
        self.elapsed += dt;
        self.sample_timer += dt;

        // Probabilidade de decaimento no intervalo dt: P = 1 - exp(-lambda * dt)
        let decay_prob = 1.0 - (-self.lambda * dt).exp();

        for n in &mut self.nuclei {
            if n.flash_timer > 0.0 {
                n.flash_timer = (n.flash_timer - dt).max(0.0);
            }
            if !n.decayed && gen_range(0.0, 1.0) < decay_prob {
                n.decayed = true;
                n.flash_timer = 0.35;

                let angle = gen_range(0.0, std::f32::consts::TAU);
                let speed = gen_range(160.0, 280.0);
                self.particles.push(RadiationParticle {
                    pos: n.pos,
                    vel: vec2(angle.cos(), angle.sin()) * speed,
                    life: 0.7,
                });
            }
        }

        for p in &mut self.particles {
            p.pos += p.vel * dt;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);

        if self.sample_timer >= 0.15 && self.elapsed <= 30.0 {
            self.sample_timer = 0.0;
            let ratio = self.active_count() as f32 / self.nuclei.len() as f32;
            self.history_empirical.push((self.elapsed, ratio));
        }
    }

    fn draw(&self) {
        // Desenhar nucleos
        for n in &self.nuclei {
            let color = if !n.decayed {
                Color::from_rgba(56, 189, 248, 255)
            } else if n.flash_timer > 0.0 {
                YELLOW
            } else {
                Color::from_rgba(71, 85, 105, 180)
            };
            draw_circle(n.pos.x, n.pos.y, 7.0, color);
        }

        // Particulas alfa/beta emitidas
        for p in &self.particles {
            let alpha = (p.life / 0.7).clamp(0.0, 1.0);
            draw_circle(p.pos.x, p.pos.y, 2.5, Color::new(1.0, 0.85, 0.2, alpha));
        }

        // Grafico N(t) vs Teorico
        let gx = screen_width() - 440.0;
        let gy = 210.0;
        let gw = 400.0;
        let gh = 260.0;

        if gx > 620.0 {
            draw_rectangle(gx, gy, gw, gh, Color::from_rgba(20, 24, 33, 220));
            draw_rectangle_lines(gx, gy, gw, gh, 1.0, GRAY);
            draw_text("Curva de Decaimento N(t)/N0", gx + 12.0, gy + 22.0, 17.0, WHITE);
            draw_text("Azul: Teorico | Verde: Simulacao", gx + 12.0, gy + 42.0, 14.0, LIGHTGRAY);

            let max_t = 25.0_f32;
            let plot_x = gx + 20.0;
            let plot_y = gy + 55.0;
            let plot_w = gw - 40.0;
            let plot_h = gh - 75.0;

            // Curva teorica
            let steps = 80;
            for i in 0..steps {
                let t0 = (i as f32 / steps as f32) * max_t;
                let t1 = ((i + 1) as f32 / steps as f32) * max_t;
                let y0 = (-self.lambda * t0).exp();
                let y1 = (-self.lambda * t1).exp();

                draw_line(
                    plot_x + (t0 / max_t) * plot_w,
                    plot_y + plot_h * (1.0 - y0),
                    plot_x + (t1 / max_t) * plot_w,
                    plot_y + plot_h * (1.0 - y1),
                    2.0,
                    SKYBLUE,
                );
            }

            // Curva empirica
            for w in self.history_empirical.windows(2) {
                let (t0, r0) = w[0];
                let (t1, r1) = w[1];
                if t1 <= max_t {
                    draw_line(
                        plot_x + (t0 / max_t) * plot_w,
                        plot_y + plot_h * (1.0 - r0),
                        plot_x + (t1 / max_t) * plot_w,
                        plot_y + plot_h * (1.0 - r1),
                        2.0,
                        GREEN,
                    );
                }
            }
        }
    }
}
