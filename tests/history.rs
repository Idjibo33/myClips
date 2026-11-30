use myclips::store::{Capture, Store};

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("history.db")).unwrap();
    (dir, store)
}

#[test]
fn persists_utf8_and_binary_images() {
    let (dir, mut s) = store();
    s.capture("text/plain", "Bonjour à Niamey 🦀".as_bytes())
        .unwrap();
    let png = b"\x89PNG\r\n\x1a\n\0\xff";
    s.capture("image/png", png).unwrap();
    drop(s);
    let s = Store::open(&dir.path().join("history.db")).unwrap();
    let items = s.list("", false).unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(s.content(items[0].id).unwrap().data, png);
    assert_eq!(s.list("NIAMEY", false).unwrap().len(), 1);
}

#[test]
fn duplicate_moves_to_top_and_keeps_favorite() {
    let (_dir, mut s) = store();
    s.capture("text/plain", b"alpha").unwrap();
    let id = s.list("", false).unwrap()[0].id;
    s.toggle_pin(id).unwrap();
    s.capture("text/plain", b"beta").unwrap();
    s.capture("text/plain", b"alpha").unwrap();
    let items = s.list("", false).unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].id, id);
    assert!(items[0].pinned);
    assert_eq!(s.list("", true).unwrap().len(), 1);
}

#[test]
fn evicts_oldest_unpinned_for_both_limits() {
    let (_dir, mut s) = store();
    s.set_limits(2, 10).unwrap();
    s.capture("text/plain", b"aaaa").unwrap();
    let favorite = s.list("", false).unwrap()[0].id;
    s.toggle_pin(favorite).unwrap();
    s.capture("text/plain", b"bbbb").unwrap();
    s.capture("text/plain", b"cccccc").unwrap();
    assert_eq!(s.list("", false).unwrap().len(), 2);
    assert_eq!(s.stats().unwrap().bytes, 10);
    assert!(s.content(favorite).is_ok());
    assert!(s.list("bbbb", false).unwrap().is_empty());
}

#[test]
fn favorites_block_capture_without_destroying_history() {
    let (_dir, mut s) = store();
    s.set_limits(1, 10).unwrap();
    s.capture("text/plain", b"favorite").unwrap();
    let id = s.list("", false).unwrap()[0].id;
    s.toggle_pin(id).unwrap();
    assert_eq!(s.capture("text/plain", b"new").unwrap(), Capture::Blocked);
    assert!(s.stats().unwrap().blocked);
    assert_eq!(s.content(id).unwrap().data, b"favorite");
    s.toggle_pin(id).unwrap();
    assert_eq!(s.capture("text/plain", b"new").unwrap(), Capture::Stored);
    assert!(!s.stats().unwrap().blocked);
}

#[test]
fn oversized_item_and_invalid_limits_do_not_evict_anything() {
    let (_dir, mut s) = store();
    s.set_limits(2, 5).unwrap();
    s.capture("text/plain", b"hello").unwrap();
    assert_eq!(
        s.capture("text/plain", b"too large").unwrap(),
        Capture::TooLarge
    );
    assert_eq!(s.list("", false).unwrap().len(), 1);
    let id = s.list("", false).unwrap()[0].id;
    s.toggle_pin(id).unwrap();
    assert!(s.set_limits(2, 4).is_err());
    assert!(s.set_limits(0, 5).is_err());
    assert_eq!(s.stats().unwrap().max_bytes, 5);
}

#[test]
fn pause_delete_and_clear_are_persistent() {
    let (_dir, mut s) = store();
    s.set_paused(true).unwrap();
    assert_eq!(s.capture("text/plain", b"secret").unwrap(), Capture::Paused);
    assert!(s.list("", false).unwrap().is_empty());
    s.set_paused(false).unwrap();
    s.capture("text/plain", b"first").unwrap();
    let id = s.list("", false).unwrap()[0].id;
    s.delete(id).unwrap();
    assert!(s.content(id).is_err());
    s.capture("text/plain", b"second").unwrap();
    s.clear().unwrap();
    assert_eq!(s.stats().unwrap().count, 0);
}

#[test]
fn restore_is_retried_until_acknowledged_and_deleted_items_cancel_it() {
    let (_dir, mut s) = store();
    s.capture("text/plain", b"restore").unwrap();
    let id = s.list("", false).unwrap()[0].id;
    s.request_restore(id).unwrap();
    let first = s.bridge().unwrap().restore.unwrap();
    assert!(!s.restore_confirmed(first.token).unwrap());
    assert_eq!(s.bridge().unwrap().restore.unwrap().token, first.token);
    s.ack_restore(first.token - 1).unwrap();
    assert!(s.bridge().unwrap().restore.is_some());
    s.ack_restore(first.token).unwrap();
    assert!(s.restore_confirmed(first.token).unwrap());
    assert!(s.bridge().unwrap().restore.is_none());
    s.request_restore(id).unwrap();
    s.delete(id).unwrap();
    assert!(s.bridge().unwrap().restore.is_none());
}

#[test]
fn old_restore_requests_expire_instead_of_overwriting_a_later_clipboard() {
    let (dir, mut s) = store();
    s.capture("text/plain", b"old").unwrap();
    let id = s.list("", false).unwrap()[0].id;
    let token = s.request_restore(id).unwrap();
    let conn = rusqlite::Connection::open(dir.path().join("history.db")).unwrap();
    conn.execute("UPDATE settings SET restore_requested=0", [])
        .unwrap();
    assert!(s.bridge().unwrap().restore.is_none());
    assert!(!s.restore_confirmed(token).unwrap());
}

#[test]
fn unsupported_and_invalid_text_are_rejected() {
    let (_dir, mut s) = store();
    assert!(s.capture("application/octet-stream", b"a").is_err());
    assert!(s.capture("text/plain", b"\xff").is_err());
    assert_eq!(s.capture("text/plain", b"").unwrap(), Capture::Empty);
}

#[test]
fn nul_in_copied_text_is_preserved_but_safe_in_the_ui_preview() {
    let (_dir, mut s) = store();
    s.capture("text/plain", b"hello\0world").unwrap();
    let item = s.list("", false).unwrap().remove(0);
    assert_eq!(s.content(item.id).unwrap().data, b"hello\0world");
    assert!(!item.preview.contains('\0'));
}

#[test]
fn search_includes_text_beyond_preview_and_sql_wildcards_are_literal() {
    let (_dir, mut s) = store();
    let text = format!("{}ÉCOLE 100%_", "a".repeat(300));
    s.capture("text/plain", text.as_bytes()).unwrap();
    assert_eq!(s.list("école 100%_", false).unwrap().len(), 1);
    assert!(s.list("' OR 1=1 --", false).unwrap().is_empty());
}

#[test]
fn storage_is_private_and_database_symlinks_are_refused() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let (dir, _s) = store();
    assert_eq!(
        std::fs::metadata(dir.path()).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert_eq!(
        std::fs::metadata(dir.path().join("history.db"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    symlink(dir.path().join("history.db"), dir.path().join("link.db")).unwrap();
    assert!(Store::open(&dir.path().join("link.db")).is_err());
}

#[test]
fn concurrent_captures_do_not_lose_items() {
    let (dir, _s) = store();
    let jobs: Vec<_> = (0..8)
        .map(|i| {
            let path = dir.path().join("history.db");
            std::thread::spawn(move || {
                let mut s = Store::open(&path).unwrap();
                s.capture("text/plain", format!("clip {i}").as_bytes())
                    .unwrap();
            })
        })
        .collect();
    for job in jobs {
        job.join().unwrap();
    }
    let s = Store::open(&dir.path().join("history.db")).unwrap();
    assert_eq!(s.stats().unwrap().count, 8);
}
