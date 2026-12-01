// src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod resources;
mod system;

fn main() {
    system::overlay::executar();
}