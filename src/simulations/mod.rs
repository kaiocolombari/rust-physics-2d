pub mod radioactive;
pub mod particles;
pub mod gravity;
pub mod lennard_jones;
pub mod double_pendulum;

pub trait Simulation {
    fn title(&self) -> &str;
    fn controls_hint(&self) -> &str;
    fn metrics_text(&self) -> String;
    fn reset(&mut self);
    fn handle_input(&mut self);
    fn update(&mut self, dt: f32);
    fn draw(&self);
}
