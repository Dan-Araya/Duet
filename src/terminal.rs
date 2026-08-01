//! La terminal integrada: un widget VTE real, no una emulación.
//!
//! VTE parsea la secuencia OSC 7 que emite la shell en cada prompt (en Fedora,
//! `/etc/profile.d/vte.sh` la configura sola) y expone el directorio actual
//! como propiedad. Eso es lo que hace posible la sincronización terminal->vista.

use adw::prelude::*;
use gtk::{gdk, gio, glib};
use std::path::Path;
use vte::prelude::*;

/// Paleta ANSI. Duplica los valores de `resources/style.css` a propósito: VTE
/// no toma colores por CSS, hay que dárselos por API.
const BG: &str = "#131417";
const FG: &str = "#c9cad1";
const PALETTE: [&str; 16] = [
    "#2a2b31", "#c86a6a", "#8fa876", "#d7a065", "#7a95b8", "#b08bbb", "#6fa8a0", "#9a9ba3",
    "#4a4b53", "#e08585", "#a8c48d", "#e8bb85", "#95aecf", "#c0a0c8", "#8ac4bb", "#e6e6ea",
];

pub fn build(cwd: &Path) -> vte::Terminal {
    let term = vte::Terminal::new();
    term.set_vexpand(true);
    term.set_hexpand(true);
    term.set_scrollback_lines(20_000);
    term.set_audible_bell(false);
    term.set_cursor_blink_mode(vte::CursorBlinkMode::Off);
    term.set_font(Some(&gtk::pango::FontDescription::from_string(
        "monospace 10.5",
    )));

    apply_colors(&term);
    spawn_shell(&term, cwd);

    term
}

fn apply_colors(term: &vte::Terminal) {
    let parse = |s: &str| gdk::RGBA::parse(s).unwrap_or(gdk::RGBA::BLACK);
    let palette: Vec<gdk::RGBA> = PALETTE.iter().map(|c| parse(c)).collect();
    let palette_refs: Vec<&gdk::RGBA> = palette.iter().collect();
    term.set_colors(Some(&parse(FG)), Some(&parse(BG)), &palette_refs);
}

fn spawn_shell(term: &vte::Terminal, cwd: &Path) {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
    let cwd = cwd.to_string_lossy().to_string();

    term.spawn_async(
        vte::PtyFlags::DEFAULT,
        Some(&cwd),
        &[shell.as_str()],
        &[],
        glib::SpawnFlags::DEFAULT,
        || {},
        -1,
        gio::Cancellable::NONE,
        |res| {
            if let Err(e) = res {
                eprintln!("no se pudo lanzar la shell: {e}");
            }
        },
    );
}

/// Avisa cada vez que la shell reporta un directorio nuevo vía OSC 7.
///
/// VTE 0.78 deprecó `current-directory-uri` en favor del sistema de termprops
/// (la propiedad `vte.cwd`), pero los bindings de vte4 0.10 todavía no generan
/// el getter de termprops de tipo URI: `vte_terminal_ref_termprop_uri` está
/// comentado en `src/auto/terminal.rs`. La API vieja sigue funcionando, así que
/// la usamos aislada acá y migramos cuando el binding exista.
#[allow(deprecated)]
pub fn connect_cwd_changed(term: &vte::Terminal, f: impl Fn(gio::File) + 'static) {
    term.connect_current_directory_uri_notify(move |term| {
        if let Some(uri) = term.current_directory_uri() {
            f(gio::File::for_uri(&uri));
        }
    });
}

/// Manda un `cd` a la shell. El espacio inicial evita ensuciar el historial
/// cuando `HISTCONTROL` incluye `ignorespace`.
pub fn change_dir(term: &vte::Terminal, path: &Path) {
    let cmd = format!(" cd {}\n", quote(&path.to_string_lossy()));
    term.feed_child(cmd.as_bytes());
}

/// Comillado POSIX: envolver en comillas simples y escapar las que haya dentro.
fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}
