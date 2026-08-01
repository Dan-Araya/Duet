//! Carga de la hoja de estilos, con recarga en caliente durante el desarrollo.
//!
//! En release el CSS va embebido en el binario. En desarrollo se lee desde
//! `resources/style.css` y se vigila con `GFileMonitor`, así que guardar el
//! archivo repinta la ventana sin recompilar.

use adw::prelude::*;
use gtk::{gdk, gio};
use std::cell::RefCell;
use std::path::PathBuf;

const EMBEDDED: &str = include_str!("../resources/style.css");

thread_local! {
    /// El monitor debe seguir vivo para que siga emitiendo señales.
    static MONITOR: RefCell<Option<gio::FileMonitor>> = const { RefCell::new(None) };
}

/// Ruta del CSS editable, si existe. `DUET_CSS` permite apuntar a otra hoja.
fn css_path() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("DUET_CSS") {
        let p = PathBuf::from(p);
        if p.exists() {
            return Some(p);
        }
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/style.css");
    dev.exists().then_some(dev)
}

fn load(provider: &gtk::CssProvider) {
    match css_path() {
        Some(path) => provider.load_from_path(path),
        None => provider.load_from_string(EMBEDDED),
    }
}

pub fn install() {
    let provider = gtk::CssProvider::new();
    load(&provider);

    let display = gdk::Display::default().expect("no hay display disponible");
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let Some(path) = css_path() else { return };
    let file = gio::File::for_path(&path);
    let Ok(monitor) = file.monitor_file(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE) else {
        return;
    };

    monitor.connect_changed(move |_, _, _, event| {
        use gio::FileMonitorEvent::*;
        if matches!(event, ChangesDoneHint | Created | Renamed) {
            load(&provider);
            eprintln!("· style.css recargado");
        }
    });

    MONITOR.with(|m| *m.borrow_mut() = Some(monitor));
}
