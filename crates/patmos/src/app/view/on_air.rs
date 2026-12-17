//! One rule for putting a centre card on air.
//!
//! The header switch is `one_click`. A card gesture is a click, a double click or Enter on
//! that card. Enter with nothing selected is not a card gesture: the caller selects the card
//! after the live one, or the first, and does not call [`on_air`].

/// What the operator did to a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Gesture {
    Click,
    DoubleClick,
    Enter,
}

/// What that gesture does to the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Select,
    GoLive,
}

/// What `gesture` does to a card.
///
/// `one_click` is the header switch. `live` is whether this card is on air.
/// Off: a click selects, a double click goes on air, and Enter goes on air when the card
/// is not live. On: a click, a double click and Enter go on air, each once. A double click
/// on a card the click just put on air does nothing.
/// The song grid, the deck grid and a video, image or announcement card call this. Enter
/// with nothing selected does not: the caller picks the next card and leaves this function
/// alone.
pub(crate) fn on_air(gesture: Gesture, one_click: bool, live: bool) -> Option<Act> {
    match (gesture, one_click, live) {
        (Gesture::Click, false, _) => Some(Act::Select),
        (Gesture::Click, true, _) => Some(Act::GoLive),
        (Gesture::DoubleClick, true, true) => None,
        (Gesture::DoubleClick, _, _) => Some(Act::GoLive),
        (Gesture::Enter, false, true) => None,
        (Gesture::Enter, _, _) => Some(Act::GoLive),
    }
}

#[cfg(test)]
mod tests {
    use super::{Act, Gesture, on_air};

    #[test]
    fn every_gesture_switch_and_live_state() {
        let cases = [
            (Gesture::Click, false, false, Some(Act::Select)),
            (Gesture::Click, false, true, Some(Act::Select)),
            (Gesture::Click, true, false, Some(Act::GoLive)),
            (Gesture::Click, true, true, Some(Act::GoLive)),
            (Gesture::DoubleClick, false, false, Some(Act::GoLive)),
            (Gesture::DoubleClick, false, true, Some(Act::GoLive)),
            (Gesture::DoubleClick, true, false, Some(Act::GoLive)),
            (Gesture::DoubleClick, true, true, None),
            (Gesture::Enter, false, false, Some(Act::GoLive)),
            (Gesture::Enter, false, true, None),
            (Gesture::Enter, true, false, Some(Act::GoLive)),
            (Gesture::Enter, true, true, Some(Act::GoLive)),
        ];
        assert_eq!(cases.len(), 12, "every gesture, switch and live bit");
        for (gesture, one_click, live, expect) in cases {
            assert_eq!(
                on_air(gesture, one_click, live),
                expect,
                "{gesture:?} one_click={one_click} live={live}"
            );
        }
    }
}
