#![cfg_attr(windows, windows_subsystem = "windows")]
use totui::client::start;

fn fail(why: &str, code: i32) -> ! {
    eprintln!("{why}");
    let _ = sdl2::messagebox::show_simple_message_box(
        sdl2::messagebox::MessageBoxFlag::ERROR,
        "ToTEngine",
        why,
        None,
    );
    std::process::exit(code)
}

fn main() {
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    let mut client = totui::client::Client::new(
        std::env::var("CIVTOT_HOME").unwrap_or_default(),
        totui::client::storage::default_folder(),
    );
    // Other words were never read here and still are not.
    let watch = start::watch_of(&mut args);
    if let Err(why) = watch.and_then(|w| w.map_or(Ok(()), |w| client.watch_from_command(&w))) {
        fail(&why, 2);
    }
    if let Err(error) = totui::client::desktop::run(client) {
        fail(&error, 1);
    }
}
