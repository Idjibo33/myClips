use base64::{engine::general_purpose::STANDARD, Engine};
use gtk::prelude::*;
use myclips::store::Store;
use std::time::Duration;

#[test]
#[ignore = "Nécessite une session GTK et D-Bus isolée : voir docs/manual-tests.md"]
fn renders_history_and_image_thumbnail() {
    let data = tempfile::tempdir().unwrap();
    std::env::set_var("XDG_DATA_HOME", data.path());
    let mut store = Store::open(&data.path().join("myclips/history.db")).unwrap();
    store
        .capture("text/plain", "Bonjour à Niamey 🦀".as_bytes())
        .unwrap();
    let id = store.list("", false).unwrap()[0].id;
    store.toggle_pin(id).unwrap();
    store
        .capture("text/plain", b"Une idee a garder pour plus tard.")
        .unwrap();
    let png = STANDARD.decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=").unwrap();
    store.capture("image/png", &png).unwrap();
    drop(store);
    gtk::glib::timeout_add_local_once(Duration::from_millis(1200), || {
        let window = gtk::Window::list_toplevels()
            .into_iter()
            .find_map(|widget| widget.downcast::<gtk::ApplicationWindow>().ok())
            .expect("Fenêtre principale");
        assert_eq!(window.title().as_deref(), Some("MyClips"));
        assert!(window.is_visible());
        assert!(window
            .titlebar()
            .is_some_and(|bar| bar.is::<gtk::HeaderBar>()));
        assert!(window.lookup_action("storage-settings").is_some());
        assert!(window.lookup_action("clear-history").is_some());
        let mut labels = Vec::new();
        collect_labels(window.upcast_ref(), &mut labels);
        assert!(
            labels
                .iter()
                .any(|label| label.contains("Bonjour à Niamey")),
            "Texte absent : {labels:?}"
        );
        assert!(
            labels.iter().any(|label| label.contains("Image copiée")),
            "Image absente"
        );
        assert!(
            labels
                .iter()
                .any(|label| label.contains("3 / 500 éléments")),
            "Compteur absent"
        );
        if let Some(path) = std::env::var_os("MYCLIPS_TEST_SCREENSHOT") {
            let paintable = gtk::WidgetPaintable::new(Some(&window));
            let snapshot = gtk::Snapshot::new();
            paintable.snapshot(&snapshot, window.width() as f64, window.height() as f64);
            let node = snapshot.to_node().expect("Scène graphique GTK");
            let texture = window.renderer().unwrap().render_texture(&node, None);
            texture.save_to_png(path).unwrap();
        }
        window.application().unwrap().quit();
    });
    assert_eq!(myclips::ui::run(), gtk::glib::ExitCode::SUCCESS);
}

fn collect_labels(widget: &gtk::Widget, labels: &mut Vec<String>) {
    if let Some(label) = widget.downcast_ref::<gtk::Label>() {
        labels.push(label.text().to_string());
    }
    let mut child = widget.first_child();
    while let Some(widget) = child {
        collect_labels(&widget, labels);
        child = widget.next_sibling();
    }
}
