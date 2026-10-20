// Evita la ventana de consola adicional en Windows en las versiones de publicación.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    factora_desktop_lib::run()
}
