//! El modelo de datos: la cadena de GListModel que alimenta la vista.
//!
//! `DirectoryList` (enumera async y se auto-actualiza ante cambios en disco)
//!   -> `FilterListModel`  (archivos ocultos)
//!   -> `SortListModel`    (directorios primero, luego criterio de columna)
//!   -> `MultiSelection`   (lo que consume la vista)
//!
//! Toda la cadena es perezosa: un directorio con 100k entradas no materializa
//! 100k widgets.

use adw::prelude::*;
use gtk::{gio, glib};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Atributos que le pedimos a GIO por entrada. Pedir de más cuesta caro en
/// directorios grandes; `thumbnail::path` se sumará cuando haya vista de grilla.
pub const ATTRS: &str = "standard::name,standard::display-name,standard::icon,\
standard::content-type,standard::type,standard::size,standard::is-hidden,\
standard::is-backup,time::modified";

/// El `GFile` correspondiente a un `GFileInfo` emitido por `DirectoryList`.
pub fn file_of(info: &gio::FileInfo) -> Option<gio::File> {
    info.attribute_object("standard::file")
        .and_downcast::<gio::File>()
}

pub fn is_dir(info: &gio::FileInfo) -> bool {
    info.file_type() == gio::FileType::Directory
}

fn info_of(obj: &glib::Object) -> Option<gio::FileInfo> {
    obj.clone().downcast::<gio::FileInfo>().ok()
}

type Listener = Rc<dyn Fn(&Navigator)>;

/// Estado de navegación: dónde estamos, cómo llegamos y a dónde podemos volver.
pub struct Navigator {
    pub dir_list: gtk::DirectoryList,
    pub selection: gtk::MultiSelection,
    /// Cadena de criterios de orden. Ya contiene "directorios primero"; la vista
    /// le agrega después el sorter de las columnas y el desempate por nombre.
    pub sorter: gtk::MultiSorter,
    current: RefCell<gio::File>,
    filter: gtk::CustomFilter,
    show_hidden: Rc<Cell<bool>>,
    back: RefCell<Vec<gio::File>>,
    forward: RefCell<Vec<gio::File>>,
    listeners: RefCell<Vec<Listener>>,
}

impl Navigator {
    pub fn new(start: &gio::File) -> Rc<Self> {
        let dir_list = gtk::DirectoryList::new(Some(ATTRS), Some(start));
        dir_list.set_io_priority(glib::Priority::DEFAULT_IDLE);

        let show_hidden = Rc::new(Cell::new(false));
        let filter = gtk::CustomFilter::new({
            let show_hidden = show_hidden.clone();
            move |obj| {
                if show_hidden.get() {
                    return true;
                }
                info_of(obj).is_none_or(|i| !i.is_hidden() && !i.is_backup())
            }
        });
        let filtered = gtk::FilterListModel::new(Some(dir_list.clone()), Some(filter.clone()));

        let dirs_first = gtk::CustomSorter::new(|a, b| {
            let (a, b) = (info_of(a), info_of(b));
            match (a.as_ref().is_some_and(is_dir), b.as_ref().is_some_and(is_dir)) {
                (true, false) => gtk::Ordering::Smaller,
                (false, true) => gtk::Ordering::Larger,
                _ => gtk::Ordering::Equal,
            }
        });
        let sorter = gtk::MultiSorter::new();
        sorter.append(dirs_first);

        let sorted = gtk::SortListModel::new(Some(filtered), Some(sorter.clone()));
        let selection = gtk::MultiSelection::new(Some(sorted));

        Rc::new(Self {
            dir_list,
            selection,
            sorter,
            current: RefCell::new(start.clone()),
            filter,
            show_hidden,
            back: RefCell::new(Vec::new()),
            forward: RefCell::new(Vec::new()),
            listeners: RefCell::new(Vec::new()),
        })
    }

    pub fn current(&self) -> gio::File {
        self.current.borrow().clone()
    }

    pub fn connect_changed(&self, f: impl Fn(&Navigator) + 'static) {
        self.listeners.borrow_mut().push(Rc::new(f));
    }

    fn emit(&self) {
        let listeners = self.listeners.borrow().clone();
        for l in listeners {
            l(self);
        }
    }

    /// Va a `dest` registrando el salto en el historial.
    pub fn go_to(&self, dest: &gio::File) {
        let current = self.current();
        if current.equal(dest) {
            return;
        }
        self.back.borrow_mut().push(current);
        self.forward.borrow_mut().clear();
        self.set_dir(dest);
    }

    /// Va a `dest` sin tocar el historial: para cuando la terminal manda.
    pub fn sync_to(&self, dest: &gio::File) {
        if !self.current().equal(dest) {
            self.set_dir(dest);
        }
    }

    fn set_dir(&self, dest: &gio::File) {
        *self.current.borrow_mut() = dest.clone();
        self.dir_list.set_file(Some(dest));
        self.emit();
    }

    // Ojo con los préstamos: `set_dir` notifica a los listeners, y esos
    // consultan `can_go_back()`. El `borrow_mut()` del historial tiene que
    // haber terminado antes, o el RefCell entra en doble préstamo y panica.
    pub fn go_back(&self) {
        let prev = self.back.borrow_mut().pop();
        if let Some(prev) = prev {
            self.forward.borrow_mut().push(self.current());
            self.set_dir(&prev);
        }
    }

    pub fn go_forward(&self) {
        let next = self.forward.borrow_mut().pop();
        if let Some(next) = next {
            self.back.borrow_mut().push(self.current());
            self.set_dir(&next);
        }
    }

    pub fn go_up(&self) {
        if let Some(parent) = self.current().parent() {
            self.go_to(&parent);
        }
    }

    pub fn can_go_back(&self) -> bool {
        !self.back.borrow().is_empty()
    }

    pub fn can_go_forward(&self) -> bool {
        !self.forward.borrow().is_empty()
    }

    pub fn can_go_up(&self) -> bool {
        self.current().parent().is_some()
    }

    #[allow(dead_code)] // lo va a usar el menú de vista
    pub fn show_hidden(&self) -> bool {
        self.show_hidden.get()
    }

    pub fn toggle_hidden(&self) {
        self.show_hidden.set(!self.show_hidden.get());
        self.filter.changed(gtk::FilterChange::Different);
    }

    pub fn refresh(&self) {
        let current = self.current();
        self.dir_list.set_file(gio::File::NONE);
        self.dir_list.set_file(Some(&current));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reproduce el panic por doble préstamo: los listeners consultan el
    /// historial mientras el propio `go_back` lo tiene prestado en exclusiva.
    #[test]
    fn navegar_con_listeners_que_consultan_el_historial() {
        gtk::init().expect("hace falta un display para inicializar GTK");

        let home = gio::File::for_path(glib::home_dir());
        let root = gio::File::for_path("/");
        let nav = Navigator::new(&home);

        nav.connect_changed(|nav| {
            let _ = nav.can_go_back();
            let _ = nav.can_go_forward();
            let _ = nav.can_go_up();
        });

        nav.go_to(&root);
        assert!(nav.current().equal(&root));

        nav.go_back();
        assert!(nav.current().equal(&home));
        assert!(nav.can_go_forward());

        nav.go_forward();
        assert!(nav.current().equal(&root));
    }
}
