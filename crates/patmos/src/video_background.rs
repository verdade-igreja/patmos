//! Which background videos the output keeps open.
//!
//! At most the live item's set key and, during a fade, the set key that fade leaves. A key that
//! is not painted (cleared background, or the output is black) stays wanted so its video can
//! pause instead of being dropped.

use std::collections::BTreeMap;

use patmos_core::{BackgroundKey, OutputState};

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
/// cleared background contribute nothing.
pub(crate) fn painted_backgrounds(
    from: &OutputState,
    to: &OutputState,
    running: bool,
) -> Vec<BackgroundKey> {
    let mut keys = Vec::new();
    push_painted(&mut keys, to);
    if running {
        push_painted(&mut keys, from);
    }
    keys
}

fn push_painted(keys: &mut Vec<BackgroundKey>, state: &OutputState) {
    if let OutputState::Show {
        background: Some(key),
        ..
    } = state
        && !keys.contains(key)
    {
        keys.push(*key);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use patmos_core::{BackgroundKey, OutputState, TemplateKey};

    use super::{painted_backgrounds, wanted_background_videos};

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
        assert!(painted_backgrounds(&OutputState::Black, &OutputState::Black, false).is_empty());
        assert!(painted_backgrounds(&show, &cleared, false).is_empty());
        assert_eq!(
            painted_backgrounds(&show, &OutputState::Black, true),
            vec![BackgroundKey(1)]
        );
        assert_eq!(
            painted_backgrounds(&show, &show, false),
            vec![BackgroundKey(1)]
        );
    }
}
