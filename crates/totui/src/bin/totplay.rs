#![cfg_attr(windows, windows_subsystem = "windows")]
use totui::client::start;

fn main() {
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    let mut open = true;
    let mut port = 0;
    let watch = start::watch_of(&mut args);
    for arg in args {
        let arg = arg.to_string_lossy();
        if arg == "--no-open" {
            open = false
        } else if let Some(value) = arg.strip_prefix("--port=") {
            port = value.parse().expect("invalid port")
        } else {
            eprintln!("usage: totplay [--no-open] [--port=N] [--watch=FILE ...] [--play=FILE ...]");
            return;
        }
    }
    let home = std::env::var("CIVTOT_HOME").unwrap_or_default();
    let mut client = totui::client::Client::new(home, totui::client::storage::default_folder());
    let started = watch.and_then(|w| w.map_or(Ok(()), |w| client.watch_from_command(&w)));
    if let Err(why) = started {
        eprintln!("{why}");
        // A Windows program without a console shows it in the browser instead.
        if !cfg!(windows) {
            std::process::exit(2);
        }
        client.show_start_error(&why);
    }
    if let Err(error) = totui::client::browser::serve(client, open, port) {
        eprintln!("{error}");
        std::process::exit(1)
    }
}
