//! Which background videos the output keeps open.
//!
//! At most the live item's set key and, during a fade, the set key that fade leaves. A key that
//! is not painted (cleared background, the output is black, or the generated lyrics layer covers
//! the still) stays wanted so its video can pause instead of being dropped.

use std::collections::BTreeMap;

use patmos_core::{BackgroundKey, OutputState};

/// What to do with one background video that is still wanted.
///
/// [`BackgroundTransport::Keep`] never seeks and never opens another player. Pause is the only
/// change, so a video that was hidden and is shown again continues from the same playhead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BackgroundTransport {
    Keep {
        paused: bool,
    },
    /// No player is open for this key. A new open starts at time 0.
    Open {
        paused: bool,
    },
}

pub(crate) fn background_transport(has_player: bool, playing: bool) -> BackgroundTransport {
    let paused = !playing;
    if has_player {
        BackgroundTransport::Keep { paused }
    } else {
        BackgroundTransport::Open { paused }
    }
}

/// `current` is the live item's set key. `outgoing` is the set key a running fade leaves.
///
/// Each wanted video key maps to whether it is painted now. `false` means the video stays open
/// and paused. A key that is neither `current` nor `outgoing` is dropped, even if `painted`
/// mentions it.
pub(crate) fn wanted_background_videos(
    current: Option<BackgroundKey>,
    outgoing: Option<BackgroundKey>,
    painted: &[BackgroundKey],
    is_video: &dyn Fn(BackgroundKey) -> bool,
) -> BTreeMap<BackgroundKey, bool> {
    let mut wanted = BTreeMap::new();
    for key in [current, outgoing].into_iter().flatten() {
        if !is_video(key) {
            continue;
        }
        let playing = painted.contains(&key);
        wanted
            .entry(key)
            .and_modify(|painted_now| *painted_now |= playing)
            .or_insert(playing);
    }
    wanted
}

/// Background keys the fade is painting. A settled fade contributes `to` only. Black and a
/// cleared background contribute nothing. When `generated` is on, a show still is covered by
/// that layer and contributes nothing, so a hidden video stays paused. A key is the picture's own:
/// a song with the run order's video as its own background keeps the one player.
pub(crate) fn painted_backgrounds(
    from: &OutputState,
    to: &OutputState,
    running: bool,
    generated: bool,
) -> Vec<BackgroundKey> {
    let mut keys = Vec::new();
    push_painted(&mut keys, to, generated);
    if running {
        push_painted(&mut keys, from, generated);
    }
    keys
}

fn push_painted(keys: &mut Vec<BackgroundKey>, state: &OutputState, generated: bool) {
    if let OutputState::Show {
        background: Some(key),
        ..
    } = state
        && (key.is_own() || !(generated && crate::backdrop::shows_lyrics(state)))
        && !keys.contains(&key.plain())
    {
        keys.push(key.plain());
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use patmos_core::{BackgroundKey, OutputState, TemplateKey};

    use super::{
        BackgroundTransport, background_transport, painted_backgrounds, wanted_background_videos,
    };

    fn is_video(key: BackgroundKey) -> bool {
        matches!(key.0, 1 | 2 | 9)
    }

    #[test]
    fn an_unpainted_video_stays_wanted_and_paused() {
        let key = BackgroundKey(1);
        let wanted = wanted_background_videos(Some(key), None, &[], &is_video);
        assert_eq!(wanted, BTreeMap::from([(key, false)]));
    }

    #[test]
    fn a_painted_video_plays() {
        let key = BackgroundKey(1);
        let wanted = wanted_background_videos(Some(key), None, &[key], &is_video);
        assert_eq!(wanted.get(&key), Some(&true));
    }

    #[test]
    fn a_lyric_change_keeps_the_same_video_playing() {
        let key = BackgroundKey(1);
        let verse = |text: &str| OutputState::Show {
            text: Some(text.to_owned()),
            background: Some(key),
            template: TemplateKey(0),
        };
        let first = verse("Graça que me alcançou");
        let second = verse("e me levantou");
        // Settled on the first verse: one player, playing.
        let settled = wanted_background_videos(
            Some(key),
            None,
            &painted_backgrounds(&first, &first, false, false),
            &is_video,
        );
        assert_eq!(
            background_transport(true, settled[&key]),
            BackgroundTransport::Keep { paused: false }
        );
        // The text-only fade to the next verse still paints that key. Do not open, seek, or pause.
        let during = wanted_background_videos(
            Some(key),
            None,
            &painted_backgrounds(&first, &second, true, false),
            &is_video,
        );
        assert_eq!(during.len(), 1);
        assert_eq!(
            background_transport(true, during[&key]),
            BackgroundTransport::Keep { paused: false }
        );
        // Another item that resolves to the same key, once its fade has settled.
        let next_item = verse("Santo é o Senhor");
        let moved = wanted_background_videos(
            Some(key),
            None,
            &painted_backgrounds(&next_item, &next_item, false, false),
            &is_video,
        );
        assert_eq!(
            background_transport(true, moved[&key]),
            BackgroundTransport::Keep { paused: false }
        );
    }

    #[test]
    fn hiding_the_video_pauses_it_and_showing_it_again_keeps_the_same_player() {
        let key = BackgroundKey(1);
        let hidden = wanted_background_videos(Some(key), None, &[], &is_video);
        assert_eq!(
            background_transport(true, hidden[&key]),
            BackgroundTransport::Keep { paused: true }
        );
        let shown = wanted_background_videos(Some(key), None, &[key], &is_video);
        assert_eq!(
            background_transport(true, shown[&key]),
            BackgroundTransport::Keep { paused: false }
        );
    }

    #[test]
    fn images_are_left_out() {
        let image = BackgroundKey(4);
        let wanted =
            wanted_background_videos(Some(image), Some(BackgroundKey(8)), &[image], &is_video);
        assert!(wanted.is_empty());
    }

    #[test]
    fn current_and_outgoing_videos_are_both_wanted() {
        let current = BackgroundKey(2);
        let outgoing = BackgroundKey(1);
        let wanted = wanted_background_videos(Some(current), Some(outgoing), &[current], &is_video);
        assert_eq!(wanted.len(), 2);
        assert!(!wanted[&outgoing]);
        assert!(wanted[&current]);
    }

    #[test]
    fn the_same_key_is_one_entry() {
        let key = BackgroundKey(1);
        let wanted = wanted_background_videos(Some(key), Some(key), &[key], &is_video);
        assert_eq!(wanted.len(), 1);
        assert!(wanted[&key]);
    }

    #[test]
    fn leaving_a_video_override_stops_it_like_an_item_background() {
        let video = BackgroundKey(1);
        let next = BackgroundKey(2);
        // During the fade the previous override is still painted, so it stays open.
        let during = wanted_background_videos(Some(next), Some(video), &[video, next], &is_video);
        assert!(during[&video]);
        assert!(during[&next]);
        // Once the fade settles, that key is neither current nor outgoing, so the player stops.
        let settled = wanted_background_videos(Some(next), None, &[next], &is_video);
        assert_eq!(settled.get(&next), Some(&true));
        assert_eq!(settled.get(&video), None);

        // Clearing the override ("Padrão") leaves no video key once the fade has settled.
        let cleared_during = wanted_background_videos(None, Some(video), &[video], &is_video);
        assert_eq!(cleared_during.get(&video), Some(&true));
        let cleared = wanted_background_videos(None, None, &[], &is_video);
        assert!(cleared.is_empty());

        // G hides the layer and leaves the override key in place, so the video pauses.
        let hidden = wanted_background_videos(Some(video), None, &[], &is_video);
        assert_eq!(hidden.get(&video), Some(&false));
    }

    #[test]
    fn a_painted_key_that_is_not_current_or_outgoing_is_dropped() {
        let extra = BackgroundKey(9);
        let wanted = wanted_background_videos(None, None, &[extra], &is_video);
        assert!(wanted.is_empty());
    }

    #[test]
    fn only_the_two_set_keys_are_wanted() {
        let wanted = wanted_background_videos(
            Some(BackgroundKey(1)),
            Some(BackgroundKey(2)),
            &[BackgroundKey(1), BackgroundKey(2), BackgroundKey(9)],
            &is_video,
        );
        assert_eq!(wanted.len(), 2);
        assert!(!wanted.contains_key(&BackgroundKey(9)));
    }

    #[test]
    fn outgoing_alone_stays_while_a_fade_leaves_it() {
        let outgoing = BackgroundKey(1);
        let wanted = wanted_background_videos(None, Some(outgoing), &[outgoing], &is_video);
        assert!(wanted[&outgoing]);
    }

    #[test]
    fn keys_come_out_in_order() {
        assert!(BackgroundKey(1) < BackgroundKey(2));
        let wanted = wanted_background_videos(
            Some(BackgroundKey(2)),
            Some(BackgroundKey(1)),
            &[BackgroundKey(1), BackgroundKey(2)],
            &is_video,
        );
        let keys: Vec<_> = wanted.keys().copied().collect();
        assert_eq!(keys, vec![BackgroundKey(1), BackgroundKey(2)]);
    }

    #[test]
    fn black_and_a_cleared_background_paint_no_key() {
        let show = OutputState::Show {
            text: None,
            background: Some(BackgroundKey(1)),
            template: TemplateKey(0),
        };
        let cleared = OutputState::Show {
            text: None,
            background: None,
            template: TemplateKey(0),
        };
        assert!(
            painted_backgrounds(&OutputState::Black, &OutputState::Black, false, false).is_empty()
        );
        assert!(painted_backgrounds(&show, &cleared, false, false).is_empty());
        assert_eq!(
            painted_backgrounds(&show, &OutputState::Black, true, false),
            vec![BackgroundKey(1)]
        );
        assert_eq!(
            painted_backgrounds(&show, &show, false, false),
            vec![BackgroundKey(1)]
        );
    }

    #[test]
    fn the_generated_layer_covers_the_still_so_its_video_pauses() {
        let key = BackgroundKey(1);
        let show = OutputState::Show {
            text: None,
            background: Some(key),
            template: TemplateKey(0),
        };
        assert!(painted_backgrounds(&show, &show, false, true).is_empty());
        let wanted = wanted_background_videos(
            Some(key),
            None,
            &painted_backgrounds(&show, &show, false, true),
            &is_video,
        );
        assert_eq!(wanted.get(&key), Some(&false));
        assert_eq!(
            background_transport(true, wanted[&key]),
            BackgroundTransport::Keep { paused: true }
        );
        // Turning the generated layer off paints the still again, so the same player resumes.
        let shown = wanted_background_videos(
            Some(key),
            None,
            &painted_backgrounds(&show, &show, false, false),
            &is_video,
        );
        assert_eq!(
            background_transport(true, shown[&key]),
            BackgroundTransport::Keep { paused: false }
        );
    }
}
