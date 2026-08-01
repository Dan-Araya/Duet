//! Barra lateral de lugares. Por ahora, los directorios estándar del usuario.

use crate::dir_model::Navigator;
use adw::prelude::*;
use gtk::{gio, glib};
use std::path::PathBuf;
use std::rc::Rc;

struct Place {
    label: String,
    icon: &'static str,
    path: PathBuf,
}

fn places() -> Vec<Place> {
    use glib::UserDirectory::*;

    let mut out = vec![Place {
        label: "Carpeta personal".into(),
        icon: "user-home-symbolic",
        path: glib::home_dir(),
    }];

    let standard = [
        (Desktop, "Escritorio", "user-desktop-symbolic"),
        (Documents, "Documentos", "folder-documents-symbolic"),
        (Downloads, "Descargas", "folder-download-symbolic"),
        (Music, "Música", "folder-music-symbolic"),
        (Pictures, "Imágenes", "folder-pictures-symbolic"),
        (Videos, "Vídeos", "folder-videos-symbolic"),
    ];

    for (dir, label, icon) in standard {
        if let Some(path) = glib::user_special_dir(dir) {
            // En algunos sistemas los especiales apuntan al home; no duplicar.
            if path != glib::home_dir() {
                out.push(Place {
                    label: label.into(),
                    icon,
                    path,
                });
            }
        }
    }

    out.push(Place {
        label: "Sistema".into(),
        icon: "drive-harddisk-symbolic",
        path: PathBuf::from("/"),
    });

    out
}

pub fn build(nav: &Rc<Navigator>) -> gtk::Widget {
    let list = gtk::ListBox::new();
    list.add_css_class("places");
    list.set_selection_mode(gtk::SelectionMode::Single);

    let entries = places();
    for place in &entries {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        row.append(&gtk::Image::from_icon_name(place.icon));
        let label = gtk::Label::new(Some(&place.label));
        label.set_xalign(0.0);
        row.append(&label);
        list.append(&row);
    }

    let paths: Vec<PathBuf> = entries.into_iter().map(|p| p.path).collect();

    let nav_for_click = nav.clone();
    let paths_for_click = paths.clone();
    list.connect_row_activated(move |_, row| {
        if let Some(path) = paths_for_click.get(row.index() as usize) {
            nav_for_click.go_to(&gio::File::for_path(path));
        }
    });

    // La selección del sidebar sigue a la navegación, venga de donde venga.
    let list_for_sync = list.clone();
    nav.connect_changed(move |nav| {
        let current = nav.current().path();
        match current.and_then(|c| paths.iter().position(|p| *p == c)) {
            Some(i) => {
                if let Some(row) = list_for_sync.row_at_index(i as i32) {
                    list_for_sync.select_row(Some(&row));
                }
            }
            None => list_for_sync.unselect_all(),
        }
    });

    let scroller = gtk::ScrolledWindow::new();
    scroller.set_hscrollbar_policy(gtk::PolicyType::Never);
    scroller.set_child(Some(&list));
    scroller.set_vexpand(true);
    scroller.upcast()
}
