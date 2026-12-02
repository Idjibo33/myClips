use crate::store::{data_path, now, Item, Result, Store};
use gtk::{gdk, gio, glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

struct Ui {
    store: RefCell<Store>,
    window: gtk::ApplicationWindow,
    list: gtk::ListBox,
    search: gtk::SearchEntry,
    status: gtk::Label,
    empty: gtk::Label,
    pause: gtk::ToggleButton,
    favorites: Cell<bool>,
    revision: Cell<i64>,
    restoring: Cell<bool>,
    items: RefCell<Vec<Item>>,
    _theme: gio::Settings,
}

pub fn run() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("io.github.ismael.MyClips")
        .build();
    app.connect_activate(|app| {
        if let Some(window) = app.active_window() {
            window.present();
            return;
        }
        match data_path().and_then(|path| Store::open(&path)) {
            Ok(store) => build(app, store),
            Err(error) => {
                eprintln!("Impossible d'ouvrir l'historique : {error}");
                let window = gtk::ApplicationWindow::builder()
                    .application(app)
                    .title("MyClips — erreur")
                    .default_width(480)
                    .build();
                let label =
                    gtk::Label::new(Some(&format!("Impossible d'ouvrir l'historique.\n{error}")));
                label.set_wrap(true);
                window.set_child(Some(&label));
                window.present();
            }
        }
    });
    app.run_with_args::<&str>(&[])
}

fn build(app: &gtk::Application, store: Store) {
    let theme = gio::Settings::new("org.gnome.desktop.interface");
    if let Some(settings) = gtk::Settings::default() {
        settings
            .set_gtk_application_prefer_dark_theme(theme.string("color-scheme") == "prefer-dark");
        theme.connect_changed(Some("color-scheme"), move |theme, _| {
            settings.set_gtk_application_prefer_dark_theme(
                theme.string("color-scheme") == "prefer-dark",
            );
        });
    }
    let provider = gtk::CssProvider::new();
    provider.load_from_string(include_str!("style.css"));
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().expect("Écran GTK disponible"),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("MyClips")
        .default_width(580)
        .default_height(700)
        .build();
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    window.set_child(Some(&root));
    let header = gtk::HeaderBar::new();
    let menu = gio::Menu::new();
    menu.append(Some("Réglages du stockage…"), Some("win.storage-settings"));
    menu.append(Some("Effacer l’historique…"), Some("win.clear-history"));
    let menu_button = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .tooltip_text("Menu MyClips")
        .menu_model(&menu)
        .build();
    menu_button.update_property(&[gtk::accessible::Property::Label("Menu MyClips")]);
    header.pack_end(&menu_button);
    window.set_titlebar(Some(&header));
    let controls = gtk::Box::new(gtk::Orientation::Vertical, 12);
    controls.add_css_class("controls");
    let search = gtk::SearchEntry::builder()
        .placeholder_text("Rechercher dans les textes…")
        .hexpand(true)
        .build();
    controls.append(&search);
    let filters = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let all = gtk::ToggleButton::with_label("Tout");
    let favorites = gtk::ToggleButton::with_label("★ Favoris");
    favorites.set_group(Some(&all));
    all.set_active(true);
    filters.append(&all);
    filters.append(&favorites);
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    filters.append(&spacer);
    let pause = gtk::ToggleButton::with_label("Pause");
    pause.set_tooltip_text(Some("Suspendre ou reprendre la capture"));
    filters.append(&pause);
    controls.append(&filters);
    root.append(&controls);
    let status = gtk::Label::new(None);
    status.set_xalign(0.0);
    status.set_wrap(true);
    status.add_css_class("status");
    root.append(&status);
    let list = gtk::ListBox::new();
    list.set_selection_mode(gtk::SelectionMode::Single);
    list.set_activate_on_single_click(true);
    list.add_css_class("history");
    let empty = gtk::Label::new(Some("Rien à retrouver pour le moment\n\nCopiez un texte ou une image.\nActivez l’extension GNOME pour lancer la capture."));
    empty.set_wrap(true);
    empty.set_justify(gtk::Justification::Center);
    empty.add_css_class("empty");
    list.set_placeholder(Some(&empty));
    let scroll = gtk::ScrolledWindow::builder()
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&list)
        .build();
    root.append(&scroll);
    let footer = gtk::Label::new(Some("↑ ↓ Naviguer    Entrée Recopier    Échap Fermer"));
    footer.add_css_class("footer");
    root.append(&footer);
    let ui = Rc::new(Ui {
        store: RefCell::new(store),
        window: window.clone(),
        list,
        search: search.clone(),
        status,
        empty,
        pause: pause.clone(),
        favorites: Cell::new(false),
        revision: Cell::new(-1),
        restoring: Cell::new(false),
        items: RefCell::new(Vec::new()),
        _theme: theme,
    });
    {
        let ui = ui.clone();
        search.connect_search_changed(move |_| ui.refresh(true));
    }
    {
        let ui = ui.clone();
        favorites.connect_toggled(move |button| {
            ui.favorites.set(button.is_active());
            ui.refresh(true);
        });
    }
    {
        let ui = ui.clone();
        pause.connect_clicked(move |button| {
            let result = ui.store.borrow().set_paused(button.is_active());
            ui.report(result);
            ui.refresh(false);
        });
    }
    {
        let ui = ui.clone();
        let settings = gio::SimpleAction::new("storage-settings", None);
        settings.connect_activate(move |_, _| ui.settings());
        window.add_action(&settings);
    }
    {
        let ui = ui.clone();
        let clear = gio::SimpleAction::new("clear-history", None);
        clear.connect_activate(move |_, _| ui.confirm_clear());
        window.add_action(&clear);
    }
    {
        let ui = ui.clone();
        ui.list
            .clone()
            .connect_row_activated(move |_, row| ui.restore(row.index()));
    }
    {
        let ui = ui.clone();
        search.connect_activate(move |_| {
            ui.restore(ui.list.selected_row().map(|row| row.index()).unwrap_or(0));
        });
    }
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    {
        let ui = ui.clone();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                ui.window.close();
            } else if key == gdk::Key::Down || key == gdk::Key::Up {
                let current = ui.list.selected_row().map(|r| r.index()).unwrap_or(-1);
                let count = ui.items.borrow().len() as i32;
                let next = if key == gdk::Key::Down {
                    current + 1
                } else {
                    current - 1
                };
                if let Some(row) = ui.list.row_at_index(next.clamp(0, (count - 1).max(0))) {
                    ui.list.select_row(Some(&row));
                    row.grab_focus();
                }
            } else {
                return glib::Propagation::Proceed;
            }
            glib::Propagation::Stop
        });
    }
    window.add_controller(keys);
    ui.refresh(true);
    {
        let ui = ui.clone();
        glib::timeout_add_local(Duration::from_secs(1), move || {
            if !ui.window.is_visible() {
                return glib::ControlFlow::Break;
            }
            ui.refresh(false);
            glib::ControlFlow::Continue
        });
    }
    window.present();
    search.grab_focus();
}

fn icon_button(icon: &str, tooltip: &str) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(tooltip)
        .build()
}

impl Ui {
    fn report(&self, result: Result<()>) {
        if let Err(error) = result {
            self.error(&error.to_string());
        }
    }

    fn error(&self, text: &str) {
        let dialog = gtk::AlertDialog::builder()
            .modal(true)
            .buttons(["Fermer"])
            .message("Action impossible")
            .detail(text)
            .build();
        dialog.show(Some(&self.window));
    }

    fn refresh(self: &Rc<Self>, force: bool) {
        let result = self.store.borrow().stats();
        let stats = match result {
            Ok(s) => s,
            Err(error) => {
                self.status
                    .set_text(&format!("Erreur de stockage : {error}"));
                return;
            }
        };
        self.pause.set_active(stats.paused);
        self.pause
            .set_label(if stats.paused { "Reprendre" } else { "Pause" });
        let state = if self.restoring.get() {
            "Recopie en cours…"
        } else if now() - stats.heartbeat > 5 {
            "Extension GNOME déconnectée"
        } else if stats.paused {
            "Capture en pause"
        } else if stats.blocked {
            "Capture bloquée : libérez des favoris ou augmentez les limites"
        } else {
            "Capture active"
        };
        self.status.set_text(&format!(
            "{state}  ·  {} / {} éléments  ·  {:.1} / {:.0} Mio",
            stats.count,
            stats.max_entries,
            stats.bytes as f64 / 1048576.0,
            stats.max_bytes as f64 / 1048576.0
        ));
        if !force && self.revision.get() == stats.revision {
            return;
        }
        let items = match self
            .store
            .borrow()
            .list(self.search.text().as_str(), self.favorites.get())
        {
            Ok(items) => items,
            Err(error) => {
                self.status
                    .set_text(&format!("Lecture impossible : {error}"));
                return;
            }
        };
        let selected = self
            .list
            .selected_row()
            .and_then(|row| self.items.borrow().get(row.index() as usize).map(|i| i.id));
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        self.empty.set_text(if !self.search.text().is_empty() { "Aucun texte correspondant" } else if self.favorites.get() { "Aucun favori\n\nUtilisez l’étoile pour conserver une copie." } else { "Rien à retrouver pour le moment\n\nCopiez un texte ou une image.\nActivez l’extension GNOME pour lancer la capture." });
        for item in &items {
            self.add_row(item);
        }
        let index = selected
            .and_then(|id| items.iter().position(|i| i.id == id))
            .unwrap_or(0);
        if let Some(row) = self.list.row_at_index(index as i32) {
            self.list.select_row(Some(&row));
        }
        *self.items.borrow_mut() = items;
        self.revision.set(stats.revision);
    }

    fn add_row(self: &Rc<Self>, item: &Item) {
        let row = gtk::ListBoxRow::new();
        let layout = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        layout.add_css_class("clip-card");
        if item.mime.starts_with("image/") {
            let picture = gtk::Picture::new();
            picture.set_size_request(88, 72);
            picture.set_content_fit(gtk::ContentFit::Contain);
            if let Ok(texture) = self.texture(item.id, 120) {
                picture.set_paintable(Some(&texture));
            }
            layout.append(&picture);
        } else {
            let icon = gtk::Image::from_icon_name("text-x-generic-symbolic");
            icon.set_pixel_size(24);
            icon.add_css_class("dim-label");
            layout.append(&icon);
        }
        let content = gtk::Box::new(gtk::Orientation::Vertical, 6);
        content.set_hexpand(true);
        let preview = gtk::Label::new(Some(if item.mime.starts_with("image/") {
            "Image copiée"
        } else {
            &item.preview
        }));
        preview.set_xalign(0.0);
        preview.set_wrap(true);
        preview.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        preview.set_lines(3);
        preview.set_ellipsize(gtk::pango::EllipsizeMode::End);
        preview.set_max_width_chars(42);
        content.append(&preview);
        let meta = gtk::Label::new(Some(&format!(
            "{} · {:.1} Ko",
            if item.mime == "text/plain" {
                "TEXTE"
            } else {
                "IMAGE"
            },
            item.size as f64 / 1024.0
        )));
        meta.set_xalign(0.0);
        meta.add_css_class("caption");
        meta.add_css_class("dim-label");
        content.append(&meta);
        layout.append(&content);
        let actions = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let pin = icon_button(
            if item.pinned {
                "starred-symbolic"
            } else {
                "non-starred-symbolic"
            },
            "Ajouter ou retirer des favoris",
        );
        let delete = icon_button("user-trash-symbolic", "Supprimer cette copie");
        pin.add_css_class("flat");
        delete.add_css_class("flat");
        actions.append(&pin);
        actions.append(&delete);
        let id = item.id;
        {
            let ui = self.clone();
            pin.connect_clicked(move |_| {
                let result = ui.store.borrow().toggle_pin(id);
                ui.report(result);
                ui.refresh(false);
            });
        }
        {
            let ui = self.clone();
            delete.connect_clicked(move |_| {
                let result = ui.store.borrow().delete(id);
                ui.report(result);
                ui.refresh(false);
            });
        }
        if item.mime.starts_with("image/") {
            let enlarge = icon_button("zoom-in-symbolic", "Agrandir l’image");
            enlarge.add_css_class("flat");
            let ui = self.clone();
            enlarge.connect_clicked(move |_| ui.preview_image(id));
            actions.append(&enlarge);
        }
        layout.append(&actions);
        row.set_child(Some(&layout));
        self.list.append(&row);
    }

    fn texture(&self, id: i64, size: i32) -> Result<gdk::Texture> {
        let content = self.store.borrow().content(id)?;
        let loader = gtk::gdk_pixbuf::PixbufLoader::with_type(if content.mime == "image/png" {
            "png"
        } else {
            "jpeg"
        })?;
        let valid = Rc::new(Cell::new(true));
        let validity = valid.clone();
        loader.connect_size_prepared(move |loader, width, height| {
            if width <= 0 || height <= 0 || width as i64 * height as i64 > 64_000_000 {
                validity.set(false);
                loader.set_size(1, 1);
            } else {
                let scale = (size as f64 / width.max(height) as f64).min(1.0);
                loader.set_size(
                    (width as f64 * scale).max(1.0) as i32,
                    (height as f64 * scale).max(1.0) as i32,
                );
            }
        });
        loader.write(&content.data)?;
        loader.close()?;
        if !valid.get() {
            return Err("Image trop grande pour l'aperçu".into());
        }
        let pixbuf = loader.pixbuf().ok_or("Image illisible")?;
        Ok(gdk::Texture::for_pixbuf(&pixbuf))
    }

    fn preview_image(&self, id: i64) {
        match self.texture(id, 1400) {
            Ok(texture) => {
                let preview = gtk::Window::builder()
                    .transient_for(&self.window)
                    .title("Aperçu de l’image")
                    .default_width(800)
                    .default_height(600)
                    .build();
                let picture = gtk::Picture::for_paintable(&texture);
                picture.set_content_fit(gtk::ContentFit::Contain);
                preview.set_child(Some(&picture));
                preview.present();
            }
            Err(error) => self.error(&error.to_string()),
        }
    }

    fn restore(self: &Rc<Self>, index: i32) {
        if self.restoring.get() {
            return;
        }
        let Some(id) = self.items.borrow().get(index as usize).map(|i| i.id) else {
            return;
        };
        match self.store.borrow().stats() {
            Ok(stats) if now() - stats.heartbeat <= 5 => {
                match self.store.borrow().request_restore(id) {
                    Ok(token) => {
                        self.restoring.set(true);
                        self.list.set_sensitive(false);
                        let ui = self.clone();
                        let started = std::time::Instant::now();
                        glib::timeout_add_local(Duration::from_millis(100), move || {
                            let acknowledged = ui.store.borrow().restore_confirmed(token).unwrap_or(false);
                            if acknowledged {
                                ui.window.close();
                                return glib::ControlFlow::Break;
                            }
                            if !ui.window.is_visible() || started.elapsed() > Duration::from_secs(8) {
                                let result = ui.store.borrow().cancel_restore(token);
                                ui.report(result);
                                ui.restoring.set(false);
                                ui.list.set_sensitive(true);
                                if ui.window.is_visible() { ui.error("La recopie n’a pas été confirmée par GNOME. Réessayez après avoir vérifié l’extension."); }
                                return glib::ControlFlow::Break;
                            }
                            glib::ControlFlow::Continue
                        });
                    },
                    Err(error) => self.error(&error.to_string()),
                }
            }
            _ => self.error("L’extension GNOME est déconnectée. Activez MyClips dans Extensions avant de recopier."),
        }
    }

    fn confirm_clear(self: &Rc<Self>) {
        let dialog = gtk::AlertDialog::builder().modal(true)
            .buttons(["Annuler", "Tout effacer"]).default_button(0).cancel_button(0)
            .message("Effacer tout l’historique ?")
            .detail("Tous les textes, images et favoris enregistrés seront supprimés. Le presse-papiers actuel reste disponible pour le collage.").build();
        let ui = self.clone();
        dialog.choose(
            Some(&self.window),
            None::<&gio::Cancellable>,
            move |response| {
                if matches!(response, Ok(1)) {
                    let result = ui.store.borrow().clear();
                    ui.report(result);
                    ui.refresh(false);
                }
            },
        );
    }

    fn settings(self: &Rc<Self>) {
        let stats = match self.store.borrow().stats() {
            Ok(s) => s,
            Err(error) => {
                self.error(&error.to_string());
                return;
            }
        };
        let dialog = gtk::Window::builder()
            .title("Réglages de MyClips")
            .transient_for(&self.window)
            .modal(true)
            .destroy_with_parent(true)
            .default_width(420)
            .build();
        let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
        dialog.set_child(Some(&content));
        content.set_margin_top(20);
        content.set_margin_bottom(20);
        content.set_margin_start(20);
        content.set_margin_end(20);
        content.append(&gtk::Label::new(Some(
            "Nombre maximal d’éléments (favoris inclus)",
        )));
        let count = gtk::SpinButton::with_range(1.0, 100_000.0, 1.0);
        count.set_value(stats.max_entries as f64);
        content.append(&count);
        content.append(&gtk::Label::new(Some(
            "Contenus conservés, en Mio (hors surcharge SQLite)",
        )));
        let size = gtk::SpinButton::with_range(1.0, 10_000.0, 1.0);
        size.set_value(stats.max_bytes as f64 / 1048576.0);
        content.append(&size);
        let note = gtk::Label::new(Some("Réduire les limites supprime les plus anciennes copies non favorites.\n\nCapture limitée à 200 Mio par copie. Les données sont locales, non chiffrées.\n\nLe raccourci se règle dans les préférences de l’extension GNOME."));
        note.set_wrap(true);
        content.append(&note);
        let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        buttons.set_halign(gtk::Align::End);
        let cancel = gtk::Button::with_label("Annuler");
        let save = gtk::Button::with_label("Enregistrer");
        save.add_css_class("suggested-action");
        buttons.append(&cancel);
        buttons.append(&save);
        content.append(&buttons);
        let weak_dialog = dialog.downgrade();
        cancel.connect_clicked(move |_| {
            if let Some(dialog) = weak_dialog.upgrade() {
                dialog.close();
            }
        });
        let ui = self.clone();
        let weak_dialog = dialog.downgrade();
        save.connect_clicked(move |_| {
            let result = ui.store.borrow_mut().set_limits(
                count.value_as_int() as i64,
                size.value_as_int() as i64 * 1048576,
            );
            if let Err(error) = result {
                ui.error(&error.to_string());
                return;
            }
            ui.refresh(false);
            if let Some(dialog) = weak_dialog.upgrade() {
                dialog.close();
            }
        });
        dialog.present();
    }
}
