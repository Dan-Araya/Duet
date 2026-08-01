//! La vista de lista: un `ColumnView` virtualizado sobre el modelo del navegador.

use crate::dir_model::{self, Navigator};
use adw::prelude::*;
use gtk::{gio, glib, pango};
use std::rc::Rc;

pub fn build(nav: &Rc<Navigator>) -> gtk::ColumnView {
    let view = gtk::ColumnView::new(Some(nav.selection.clone()));
    view.set_show_row_separators(false);
    view.set_show_column_separators(false);
    view.set_reorderable(false);
    view.set_vexpand(true);

    let name = gtk::ColumnViewColumn::new(Some("Nombre"), Some(name_factory()));
    name.set_expand(true);
    name.set_resizable(true);
    name.set_sorter(Some(&name_sorter()));

    let size = gtk::ColumnViewColumn::new(Some("Tamaño"), Some(size_factory()));
    size.set_fixed_width(110);
    size.set_sorter(Some(&size_sorter()));

    let modified = gtk::ColumnViewColumn::new(Some("Modificado"), Some(modified_factory()));
    modified.set_fixed_width(180);
    modified.set_sorter(Some(&modified_sorter()));

    view.append_column(&name);
    view.append_column(&size);
    view.append_column(&modified);

    // Completa la cadena de orden del navegador, que ya trae "directorios
    // primero": el criterio de la columna elegida y, como desempate, el nombre.
    if let Some(column_sorter) = view.sorter() {
        nav.sorter.append(column_sorter);
    }
    nav.sorter.append(name_sorter());

    // Doble clic o Enter: entrar al directorio, o abrir con la app por defecto.
    let nav_for_activate = nav.clone();
    view.connect_activate(move |view, pos| {
        let Some(info) = view
            .model()
            .and_then(|m| m.item(pos))
            .and_downcast::<gio::FileInfo>()
        else {
            return;
        };
        let Some(file) = dir_model::file_of(&info) else {
            return;
        };

        if dir_model::is_dir(&info) {
            nav_for_activate.go_to(&file);
        } else {
            let launcher = gtk::FileLauncher::new(Some(&file));
            let parent = view.root().and_downcast::<gtk::Window>();
            launcher.launch(parent.as_ref(), gio::Cancellable::NONE, |res| {
                if let Err(e) = res {
                    eprintln!("no se pudo abrir: {e}");
                }
            });
        }
    });

    view
}

// --- Factories ------------------------------------------------------------

fn name_factory() -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();

    factory.connect_setup(|_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        let icon = gtk::Image::new();
        icon.add_css_class("file-icon");
        let label = gtk::Label::new(None);
        label.set_xalign(0.0);
        label.set_ellipsize(pango::EllipsizeMode::Middle);
        label.add_css_class("file-name");
        row.append(&icon);
        row.append(&label);
        item.set_child(Some(&row));
    });

    factory.connect_bind(|_, item| {
        let Some((info, row)) = unpack::<gtk::Box>(item) else {
            return;
        };
        let Some(icon) = row.first_child().and_downcast::<gtk::Image>() else {
            return;
        };
        let Some(label) = icon.next_sibling().and_downcast::<gtk::Label>() else {
            return;
        };

        label.set_text(&info.display_name());
        match info.icon() {
            Some(gicon) => icon.set_from_gicon(&gicon),
            None => icon.set_icon_name(Some("text-x-generic-symbolic")),
        }

        if dir_model::is_dir(&info) {
            row.add_css_class("dir-row");
        } else {
            row.remove_css_class("dir-row");
        }
    });

    factory
}

fn size_factory() -> gtk::SignalListItemFactory {
    meta_factory(gtk::Align::End, |info| {
        if dir_model::is_dir(info) {
            "—".to_string()
        } else {
            glib::format_size(info.size().max(0) as u64).to_string()
        }
    })
}

fn modified_factory() -> gtk::SignalListItemFactory {
    meta_factory(gtk::Align::Start, |info| {
        info.modification_date_time()
            .and_then(|dt| dt.format("%d %b %Y  %H:%M").ok())
            .map(|s| s.to_string())
            .unwrap_or_default()
    })
}

/// Columna de texto secundario: mismo widget, distinto contenido.
fn meta_factory(
    align: gtk::Align,
    text: impl Fn(&gio::FileInfo) -> String + 'static,
) -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();

    factory.connect_setup(move |_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let label = gtk::Label::new(None);
        label.set_halign(align);
        label.set_ellipsize(pango::EllipsizeMode::End);
        label.add_css_class("file-meta");
        item.set_child(Some(&label));
    });

    factory.connect_bind(move |_, item| {
        if let Some((info, label)) = unpack::<gtk::Label>(item) {
            label.set_text(&text(&info));
        }
    });

    factory
}

fn unpack<W: IsA<gtk::Widget>>(item: &glib::Object) -> Option<(gio::FileInfo, W)> {
    let item = item.downcast_ref::<gtk::ListItem>()?;
    let info = item.item().and_downcast::<gio::FileInfo>()?;
    let child = item.child().and_downcast::<W>()?;
    Some((info, child))
}

// --- Sorters --------------------------------------------------------------

fn compare<T: Ord>(key: impl Fn(&gio::FileInfo) -> T + 'static) -> gtk::CustomSorter {
    gtk::CustomSorter::new(move |a, b| {
        let (Some(a), Some(b)) = (
            a.clone().downcast::<gio::FileInfo>().ok(),
            b.clone().downcast::<gio::FileInfo>().ok(),
        ) else {
            return gtk::Ordering::Equal;
        };
        key(&a).cmp(&key(&b)).into()
    })
}

fn name_sorter() -> gtk::CustomSorter {
    compare(|info| info.display_name().to_lowercase())
}

fn size_sorter() -> gtk::CustomSorter {
    compare(|info| info.size())
}

fn modified_sorter() -> gtk::CustomSorter {
    compare(|info| {
        info.modification_date_time()
            .map(|dt| dt.to_unix())
            .unwrap_or(0)
    })
}
