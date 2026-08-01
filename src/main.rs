//! Duet — un gestor de archivos con terminal integrada.

mod dir_model;
mod file_view;
mod sidebar;
mod style;
mod terminal;
mod window;

use adw::prelude::*;
use gtk::glib;

const APP_ID: &str = "dev.duet.Duet";

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();

    app.connect_startup(|app| {
        style::install();

        for (action, accels) in [
            ("win.toggle-terminal", &["F4", "<Control>grave"][..]),
            ("win.toggle-sidebar", &["F9"]),
            ("win.go-back", &["<Alt>Left"]),
            ("win.go-forward", &["<Alt>Right"]),
            ("win.go-up", &["<Alt>Up"]),
            ("win.refresh", &["F5", "<Control>r"]),
            ("win.toggle-hidden", &["<Control>h"]),
        ] {
            app.set_accels_for_action(action, accels);
        }
    });

    app.connect_activate(|app| window::build(app).present());

    app.run()
}
