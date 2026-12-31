mod simulations;

use macroquad::prelude::*;
use simulations::{
    Simulation,
    radioactive::RadioactiveDecaySim,
    particles::ElasticParticlesSim,
    gravity::NBodyGravitySim,
    lennard_jones::LennardJonesSim,
    double_pendulum::DoublePendulumSim,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveSim {
    Radioactive,
    Particles,
    Gravity,
    LennardJones,
    DoublePendulum,
}

#[macroquad::main("Rust 2D Physics Portfolio")]
async fn main() {
    let mut active = ActiveSim::Radioactive;
    let mut paused = false;

    let mut sim_radioactive = RadioactiveDecaySim::new();
    let mut sim_particles = ElasticParticlesSim::new();
    let mut sim_gravity = NBodyGravitySim::new();
    let mut sim_lj = LennardJonesSim::new();
    let mut sim_pendulum = DoublePendulumSim::new();

    loop {
        if is_key_pressed(KeyCode::Key1) { active = ActiveSim::Radioactive; }
        if is_key_pressed(KeyCode::Key2) { active = ActiveSim::Particles; }
        if is_key_pressed(KeyCode::Key3) { active = ActiveSim::Gravity; }
        if is_key_pressed(KeyCode::Key4) { active = ActiveSim::LennardJones; }
        if is_key_pressed(KeyCode::Key5) { active = ActiveSim::DoublePendulum; }
        if is_key_pressed(KeyCode::Space) { paused = !paused; }

        let reset = is_key_pressed(KeyCode::R);
        let dt = get_frame_time().min(0.033);

        let current_sim: &mut dyn Simulation = match active {
            ActiveSim::Radioactive => &mut sim_radioactive,
            ActiveSim::Particles => &mut sim_particles,
            ActiveSim::Gravity => &mut sim_gravity,
            ActiveSim::LennardJones => &mut sim_lj,
            ActiveSim::DoublePendulum => &mut sim_pendulum,
        };

        if reset {
            current_sim.reset();
        }

        current_sim.handle_input();

        if !paused {
            current_sim.update(dt);
        }

        clear_background(Color::from_rgba(14, 17, 23, 255));
        current_sim.draw();

        draw_hud(active, paused, current_sim);

        next_frame().await;
    }
}

fn draw_hud(active: ActiveSim, paused: bool, sim: &dyn Simulation) {
    let tabs = [
        (ActiveSim::Radioactive, "[1] Decaimento Radioativo"),
        (ActiveSim::Particles, "[2] Colisao & Gas"),
        (ActiveSim::Gravity, "[3] Gravitacao N-Corpos"),
        (ActiveSim::LennardJones, "[4] Lennard-Jones"),
        (ActiveSim::DoublePendulum, "[5] Pendulo Duplo"),
    ];

    draw_rectangle(0.0, 0.0, screen_width(), 42.0, Color::from_rgba(24, 29, 39, 240));
    draw_line(0.0, 42.0, screen_width(), 42.0, 1.0, Color::from_rgba(55, 65, 81, 255));

    let mut x_offset = 14.0;
    for (id, label) in tabs {
        let is_selected = id == active;
        let text_dims = measure_text(label, None, 18, 1.0);
        let box_w = text_dims.width + 18.0;

        if is_selected {
            draw_rectangle(x_offset - 4.0, 6.0, box_w, 30.0, Color::from_rgba(59, 130, 246, 220));
        }

        let color = if is_selected { WHITE } else { LIGHTGRAY };
        draw_text(label, x_offset + 5.0, 26.0, 18.0, color);
        x_offset += box_w + 10.0;
    }

    // Info panel
    draw_rectangle(14.0, 54.0, 390.0, 125.0, Color::from_rgba(20, 24, 33, 215));
    draw_rectangle_lines(14.0, 54.0, 390.0, 125.0, 1.0, Color::from_rgba(55, 65, 81, 255));

    draw_text(sim.title(), 26.0, 78.0, 21.0, SKYBLUE);
    draw_text(sim.controls_hint(), 26.0, 102.0, 16.0, LIGHTGRAY);
    draw_text(&sim.metrics_text(), 26.0, 126.0, 16.0, GREEN);

    let status = if paused {
        "PAUSADO [Espaco] | Reiniciar [R]"
    } else {
        "RODANDO [Espaco] | Reiniciar [R]"
    };
    let status_color = if paused { ORANGE } else { GRAY };
    draw_text(status, 26.0, 156.0, 15.0, status_color);
}
