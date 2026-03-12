mod api;
mod app;
mod components;
mod ui;

fn main() {
    yew::Renderer::<app::App>::new().render();
}
