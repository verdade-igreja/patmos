//! The song index behind the search of Músicas. Titles are folded when the song list changes;
//! the lyrics are read and folded on a worker, so the window thread never waits for them.

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_library::{Library, LibraryError, SongIndex, SongSummary};

use super::lock_library;

/// The shortest time between two reads of the lyrics, so an import that writes song after song
/// is not followed one by one.
const READ_EVERY: Duration = Duration::from_millis(500);

struct Reading {
    revision: u64,
    /// The song list the worker started from.
    list: u64,
    done: Receiver<Result<SongIndex, LibraryError>>,
}

pub(in crate::app) struct SongSearch {
    index: Arc<SongIndex>,
    /// Changes with every new index: what a list was filtered from.
    serial: u64,
    /// Changes with every new song list.
    list: u64,
    /// The library revision whose lyrics are in the index.
    read: Option<u64>,
    reading: Option<Reading>,
    last: Option<Instant>,
}

impl SongSearch {
    pub(in crate::app) fn new(summaries: &[SongSummary]) -> SongSearch {
        SongSearch {
            index: Arc::new(SongIndex::new(summaries, None)),
            serial: 0,
            list: 0,
            read: None,
            reading: None,
            last: None,
        }
    }

    pub(in crate::app) fn index(&self) -> &Arc<SongIndex> {
        &self.index
    }

    pub(in crate::app) fn serial(&self) -> u64 {
        self.serial
    }

    /// The song list changed. The lyrics already folded stay until they are read again.
    pub(in crate::app) fn set_songs(&mut self, summaries: &[SongSummary]) {
        self.index = Arc::new(SongIndex::new(summaries, Some(&self.index)));
        self.serial += 1;
        self.list += 1;
        self.read = None;
    }

    /// Takes a finished read and starts one when the lyrics are older than the library. `true`
    /// when the index changed.
    pub(in crate::app) fn pump(
        &mut self,
        library: &Arc<Mutex<Library>>,
        summaries: &[SongSummary],
        ctx: &egui::Context,
    ) -> bool {
        let mut changed = false;
        if let Some(reading) = &self.reading {
            match reading.done.try_recv() {
                Ok(Ok(index)) => {
                    if reading.list == self.list {
                        self.read = Some(reading.revision);
                        self.index = Arc::new(index);
                    } else {
                        // The song list changed meanwhile: keep the new list, take the lyrics.
                        self.index = Arc::new(SongIndex::new(summaries, Some(&index)));
                    }
                    self.serial += 1;
                    self.reading = None;
                    changed = true;
                }
                Ok(Err(err)) => {
                    log::warn!("song lyrics: {err}");
                    self.read = Some(reading.revision);
                    self.reading = None;
                }
                Err(TryRecvError::Disconnected) => self.reading = None,
                Err(TryRecvError::Empty) => return false,
            }
        }
        let revision = lock_library(library).songs_revision();
        if self.read == Some(revision) {
            return changed;
        }
        if let Some(wait) = self
            .last
            .and_then(|last| READ_EVERY.checked_sub(last.elapsed()))
        {
            ctx.request_repaint_after(wait);
            return changed;
        }
        self.last = Some(Instant::now());
        let (tx, done) = channel();
        let (index, library, ctx) = (Arc::clone(&self.index), Arc::clone(library), ctx.clone());
        let spawned = std::thread::Builder::new()
            .name("song-lyrics".into())
            .spawn(move || {
                let read = index.read_lyrics(&library);
                drop(library);
                if tx.send(read).is_ok() {
                    ctx.request_repaint();
                }
            });
        match spawned {
            Ok(_) => {
                self.reading = Some(Reading {
                    revision,
                    list: self.list,
                    done,
                });
            }
            Err(err) => log::warn!("song lyrics: {err}"),
        }
        changed
    }

    /// Reads the lyrics now, on this thread.
    #[cfg(test)]
    pub(in crate::app) fn read_now(&mut self, library: &Arc<Mutex<Library>>) {
        self.index = Arc::new(self.index.read_lyrics(library).expect("lyrics"));
        self.serial += 1;
        self.read = Some(lock_library(library).songs_revision());
        self.reading = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_worker_reads_the_lyrics_and_reads_them_again_only_after_a_change() {
        let mut library = Library::open_in_memory().expect("library");
        let song = patmos_core::Song::from_pasted("Hino", "digno de louvor");
        let id = library.add_song(&song).expect("song");
        let summaries = library.summaries().expect("summaries");
        let library = Arc::new(Mutex::new(library));
        let ctx = egui::Context::default();
        let mut search = SongSearch::new(&summaries);
        assert_eq!(search.index().search("hino").len(), 1, "titles at once");
        let settle = |search: &mut SongSearch| {
            let end = Instant::now() + Duration::from_secs(10);
            loop {
                search.pump(&library, &summaries, &ctx);
                let revision = lock_library(&library).songs_revision();
                if search.read == Some(revision) && search.reading.is_none() {
                    return;
                }
                assert!(Instant::now() < end, "the lyrics never came");
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        settle(&mut search);
        assert_eq!(search.index().search("louvor").len(), 1);
        let serial = search.serial();
        for _ in 0..5 {
            assert!(!search.pump(&library, &summaries, &ctx));
        }
        assert_eq!(search.serial(), serial, "nothing changed, nothing is read");
        assert!(search.reading.is_none());

        let fixed = patmos_core::Song::from_pasted("Hino", "digno de honra");
        lock_library(&library)
            .update_song(id, &fixed, true)
            .expect("update");
        settle(&mut search);
        assert_eq!(search.index().search("honra").len(), 1);
        assert!(search.index().search("louvor").is_empty());
    }
}
