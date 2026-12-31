// Whoever clicks it on Windows gets no black window behind the game.
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

fn main() -> std::process::ExitCode {
    das_desktop::run::<telescope_client::TelescopeView, telescope_server::TelescopeRules>(
        &das_desktop::Config {
            name: "telescope",
            page: include_str!("../../client/page/page.html"),
            icon: Some(include_bytes!("../icon.png")),
        },
    )
}
