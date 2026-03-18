mod app;
mod locald;
mod settings;
mod workspaces;

fn main() -> eframe::Result<()> {
    app::launch()
}
