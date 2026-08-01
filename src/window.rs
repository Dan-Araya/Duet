//! La ventana: pega el modelo, la vista, el sidebar y la terminal, y resuelve
//! la sincronización de directorio en ambos sentidos.

use crate::dir_model::Navigator;
use crate::{file_view, sidebar, terminal};
use adw::prelude::*;
use gtk::{gio, glib};
use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

pub fn build(app: &adw::Application) -> adw::ApplicationWindow {
    let start_dir = std::env::current_dir().unwrap_or_else(|_| glib::home_dir());
    let nav = Navigator::new(&gio::File::for_path(&start_dir));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Duet")
        .default_width(1120)
        .default_height(740)
        .build();

    // --- Cabecera --------------------------------------------------------

    let back = icon_button("go-previous-symbolic", "Atrás");
    let forward = icon_button("go-next-symbolic", "Adelante");
    let up = icon_button("go-up-symbolic", "Carpeta superior");
    let toggle_sidebar = icon_button("sidebar-show-symbolic", "Mostrar u ocultar lugares");
    let toggle_term = icon_button("utilities-terminal-symbolic", "Terminal (F4)");

    let title = adw::WindowTitle::new("", "");
    let header = adw::HeaderBar::new();
    header.add_css_class("flat");
    header.set_title_widget(Some(&title));
    header.pack_start(&toggle_sidebar);
    header.pack_start(&back);
    header.pack_start(&forward);
    header.pack_start(&up);
    header.pack_end(&toggle_term);

    // --- Contenido -------------------------------------------------------

    let files = file_view::build(&nav);
    let scroller = gtk::ScrolledWindow::new();
    scroller.set_hscrollbar_policy(gtk::PolicyType::Automatic);
    scroller.set_child(Some(&files));
    scroller.set_vexpand(true);

    let term = terminal::build(&start_dir);
    let term_pane = gtk::Box::new(gtk::Orientation::Vertical, 0);
    term_pane.add_css_class("terminal-pane");
    term_pane.append(&term);

    let paned = gtk::Paned::new(gtk::Orientation::Vertical);
    paned.set_start_child(Some(&scroller));
    paned.set_end_child(Some(&term_pane));
    paned.set_resize_start_child(true);
    paned.set_resize_end_child(false);
    paned.set_shrink_end_child(false);
    // Terminal discreta por defecto: unas ocho líneas. Se agranda arrastrando.
    paned.set_position(560);

    let content = adw::ToolbarView::new();
    content.add_top_bar(&header);
    content.set_content(Some(&paned));

    // El sidebar lleva su propia cabecera vacía para que la lista no arranque
    // pegada al borde superior de la ventana.
    let side_header = adw::HeaderBar::new();
    side_header.add_css_class("flat");
    side_header.set_show_title(false);
    let side = adw::ToolbarView::new();
    side.add_top_bar(&side_header);
    side.set_content(Some(&sidebar::build(&nav)));

    let split = adw::OverlaySplitView::new();
    split.set_sidebar(Some(&side));
    split.set_content(Some(&content));
    split.set_sidebar_width_fraction(0.2);
    split.set_max_sidebar_width(280.0);

    window.set_content(Some(&split));

    // --- Sincronización de directorio ------------------------------------

    // Evita el eco: cuando la terminal manda, no le devolvemos un `cd`.
    let syncing = Rc::new(Cell::new(false));

    // Terminal -> vista, vía OSC 7.
    let nav_osc = nav.clone();
    let syncing_osc = syncing.clone();
    terminal::connect_cwd_changed(&term, move |dest| {
        if nav_osc.current().equal(&dest) {
            return;
        }
        syncing_osc.set(true);
        nav_osc.sync_to(&dest);
        syncing_osc.set(false);
    });

    // Vista -> terminal.
    let term_cd = term.clone();
    let syncing_cd = syncing.clone();
    nav.connect_changed(move |nav| {
        if syncing_cd.get() {
            return;
        }
        if let Some(path) = nav.current().path() {
            terminal::change_dir(&term_cd, &path);
        }
    });

    // --- Cabecera reactiva ------------------------------------------------

    let (back_c, forward_c, up_c) = (back.clone(), forward.clone(), up.clone());
    let refresh_chrome: Rc<dyn Fn(&Navigator)> = Rc::new(move |nav: &Navigator| {
        let current = nav.current();
        let path = current.path().unwrap_or_default();
        title.set_title(&display_name(&path));
        title.set_subtitle(&pretty_path(&path));
        back_c.set_sensitive(nav.can_go_back());
        forward_c.set_sensitive(nav.can_go_forward());
        up_c.set_sensitive(nav.can_go_up());
    });

    let chrome = refresh_chrome.clone();
    nav.connect_changed(move |nav| chrome(nav));
    refresh_chrome(&nav);

    // --- Acciones y atajos -------------------------------------------------

    let toggled = |action: &str, f: Box<dyn Fn()>| {
        let a = gio::SimpleAction::new(action, None);
        a.connect_activate(move |_, _| f());
        a
    };

    let term_pane_action = term_pane.clone();
    let term_focus = term.clone();
    window.add_action(&toggled(
        "toggle-terminal",
        Box::new(move || {
            let visible = !term_pane_action.is_visible();
            term_pane_action.set_visible(visible);
            if visible {
                term_focus.grab_focus();
            }
        }),
    ));

    let split_action = split.clone();
    window.add_action(&toggled(
        "toggle-sidebar",
        Box::new(move || split_action.set_show_sidebar(!split_action.shows_sidebar())),
    ));

    for (name, f) in [
        ("go-back", Box::new({
            let nav = nav.clone();
            move || nav.go_back()
        }) as Box<dyn Fn()>),
        ("go-forward", Box::new({
            let nav = nav.clone();
            move || nav.go_forward()
        })),
        ("go-up", Box::new({
            let nav = nav.clone();
            move || nav.go_up()
        })),
        ("refresh", Box::new({
            let nav = nav.clone();
            move || nav.refresh()
        })),
        ("toggle-hidden", Box::new({
            let nav = nav.clone();
            move || nav.toggle_hidden()
        })),
    ] {
        window.add_action(&toggled(name, f));
    }

    connect_action(&toggle_sidebar, "win.toggle-sidebar");
    connect_action(&toggle_term, "win.toggle-terminal");
    connect_action(&back, "win.go-back");
    connect_action(&forward, "win.go-forward");
    connect_action(&up, "win.go-up");

    window
}

fn connect_action(button: &gtk::Button, action: &str) {
    button.set_action_name(Some(action));
}

fn icon_button(icon: &str, tooltip: &str) -> gtk::Button {
    let button = gtk::Button::from_icon_name(icon);
    button.add_css_class("flat");
    button.set_tooltip_text(Some(tooltip));
    button
}

fn display_name(path: &Path) -> String {
    match path.file_name() {
        Some(name) => name.to_string_lossy().to_string(),
        None => "/".to_string(),
    }
}

/// Ruta legible: la carpeta personal se muestra como `~`.
fn pretty_path(path: &Path) -> String {
    let home = glib::home_dir();
    match path.strip_prefix(&home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}
