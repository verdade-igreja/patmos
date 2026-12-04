//! Dev tool: imports media files into the library a `--data-dir` would use.
//!
//! `cargo run -p patmos-library --example seed_media -- --data-dir <dir> <file>...`
//!
//! Opens `<dir>/patmos.db` (the same file `patmos --data-dir <dir>` opens, so Patmos must not be
//! running) and calls `Library::import_media` for each file, printing the id or the error.
//!
//! `--deck <name>` also adds the imported images as a deck to the newest event's run order (the
//! file dialog that makes decks in the app does not open under Xvfb).

use std::path::PathBuf;

use patmos_library::{Library, MediaKind};

fn main() {
    let mut args = std::env::args().skip(1);
    let mut data_dir: Option<PathBuf> = None;
    let mut deck: Option<String> = None;
    let mut files: Vec<PathBuf> = Vec::new();
    while let Some(arg) = args.next() {
        if arg == "--data-dir" {
            data_dir = args.next().map(PathBuf::from);
        } else if arg == "--deck" {
            deck = args.next();
        } else {
            files.push(PathBuf::from(arg));
        }
    }
    let Some(dir) = data_dir else {
        eprintln!("usage: seed_media --data-dir <dir> [--deck <name>] <file>...");
        std::process::exit(2);
    };
    let mut library = match Library::open(&dir.join("patmos.db")) {
        Ok(library) => library,
        Err(err) => {
            eprintln!("cannot open the library: {err}");
            std::process::exit(1);
        }
    };
    let mut images = Vec::new();
    for file in files {
        match library.import_media(&file) {
            Ok(id) => {
                println!("{}: id {}", file.display(), id.0);
                images.push(id);
            }
            Err(err) => println!("{}: error: {err}", file.display()),
        }
    }
    let Some(name) = deck else { return };
    images.retain(|id| {
        library
            .get_media(*id)
            .is_ok_and(|media| media.kind == MediaKind::Image)
    });
    let result = library
        .events()
        .map(|events| events.first().map(|event| event.id))
        .map_err(|err| err.to_string())
        .and_then(|event| event.ok_or_else(|| "no event yet: open Patmos once".to_owned()))
        .and_then(|event| {
            library
                .add_deck_item(event, &name, &images)
                .map_err(|err| err.to_string())
        });
    match result {
        Ok(item) => println!("deck {name}: item {}", item.0),
        Err(err) => println!("deck {name}: error: {err}"),
    }
}
