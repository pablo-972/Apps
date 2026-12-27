mod core;
mod gui;


// Rustcast only has a window. Arguments are ignored.
fn main() -> anyhow::Result<()> {
    gui::run()
}
