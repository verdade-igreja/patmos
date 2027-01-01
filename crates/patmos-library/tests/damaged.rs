//! A damaged or foreign library file: Patmos says what is wrong and changes nothing.

use patmos_library::{Library, LibraryError};

#[test]
fn a_file_that_is_not_a_database_is_left_as_it_was() {
    let dir = tempfile::tempdir().expect("temp");
    let path = dir.path().join("patmos.db");
    let junk = vec![7_u8; 8192];
    std::fs::write(&path, &junk).expect("write");
    let Err(err) = Library::open(&path) else {
        panic!("junk opened");
    };
    assert!(err.is_damaged(), "{err}");
    assert_eq!(std::fs::read(&path).expect("read"), junk);
}

#[test]
fn a_database_cut_short_does_not_panic() {
    let dir = tempfile::tempdir().expect("temp");
    let path = dir.path().join("patmos.db");
    drop(Library::open(&path).expect("new"));
    let whole = std::fs::read(&path).expect("read");
    std::fs::write(&path, &whole[..whole.len() / 3]).expect("cut");
    if let Err(err) = Library::open(&path) {
        assert!(err.is_damaged(), "{err}");
    }
}

#[test]
fn a_newer_library_is_refused_and_not_changed() {
    let dir = tempfile::tempdir().expect("temp");
    let path = dir.path().join("patmos.db");
    drop(Library::open(&path).expect("new"));
    let conn = rusqlite::Connection::open(&path).expect("raw");
    conn.pragma_update(None, "user_version", 100_000)
        .expect("version");
    drop(conn);
    assert!(matches!(Library::open(&path), Err(LibraryError::Newer)));
    let conn = rusqlite::Connection::open(&path).expect("raw");
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("version");
    assert_eq!(version, 100_000);
}

#[test]
fn a_missing_media_file_does_not_stop_the_library() {
    let dir = tempfile::tempdir().expect("temp");
    let source = dir.path().join("photo.png");
    std::fs::write(&source, b"not really a png").expect("write");
    let path = dir.path().join("patmos.db");
    let mut library = Library::open(&path).expect("new");
    let Ok(id) = library.import_media(&source) else {
        return;
    };
    let stored = library.get_media(id).expect("row").path;
    drop(library);
    std::fs::remove_file(stored).expect("remove");
    let library = Library::open(&path).expect("opens without the file");
    assert!(library.get_media(id).is_ok());
}
