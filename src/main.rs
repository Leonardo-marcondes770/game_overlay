// src/main.rs
mod app;
mod audio;
mod config;
mod viewComfort;
mod filtros;
mod leitor;
mod lupa;
mod crosshair;
mod overlay;
mod tradutor;

fn main() {
    overlay::executar();
}