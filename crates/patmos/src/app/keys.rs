//! Command keys for the operator window and the output viewport.
//!
//! A song and a video do not share a map. [`key_action`] picks from the live kind. Both viewports
//! call [`take_commands`] and push a [`VideoCommand`] into [`super::shared::Shared`] themselves.

use std::sync::Mutex;
use std::time::Instant;

use eframe::egui;
use patmos_core::Command;

use super::live::VideoCommand;
use super::shared::{
    Shared, anything_on_output, output_blacked, retarget, retarget_black, with_shared,
};

/// What is on the output, for the key map. Anything that is not a video uses the song map,
/// including an idle output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum KeyTarget {
    Song,
    Video,
}

/// One plain key with no modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum KeyAction {
    Command(Command),
    Video(VideoCommand),
    /// The Auto toggle. Ignored while a video is live: [`key_action`] does not return it then.
    Auto,
    /// F6: takes every announcement off the screen. It needs no live item.
    StopAnnouncements,
    /// F5: freezes the output, or lifts the freeze. It needs no live item.
    Freeze,
    /// F7: shows the output window, or hides it. It needs no live item. A song and a video
    /// both take it. Hiding leaves the roteiro and the live picture where they are.
    ToggleProjection,
    /// F1: opens or closes the shortcuts page.
    Shortcuts,
    /// Ctrl/Cmd + → and ←: opens the next or the previous run-order item, not on air.
    OpenItem {
        forward: bool,
    },
    /// F8: takes the item, the background and the announcements off the output. It needs no
    /// live item. A song and a video both take it. "Desfazer" puts them back.
    Reset,
    /// Ctrl/Cmd+A on the open media list. Left to a text field when one is focused.
    SelectAll,
    /// Enter on a centre card: select it, or put it on air (`view::on_air`).
    /// A song, a deck, an image and an announcement share the song map; a video has its own.
    /// Only an unmodified Enter with nothing focused and no modal or popup. A focused
    /// widget (egui presses a focused button with Enter), a dialog and a menu keep the key.
    Centre,
}

const COMMAND_KEYS: [egui::Key; 18] = [
    egui::Key::ArrowRight,
    egui::Key::Space,
    egui::Key::PageDown,
    egui::Key::ArrowLeft,
    egui::Key::PageUp,
    egui::Key::B,
    egui::Key::T,
    egui::Key::G,
    egui::Key::Period,
    egui::Key::Num1,
    egui::Key::Num2,
    egui::Key::Num3,
    egui::Key::Num4,
    egui::Key::Num5,
    egui::Key::Num6,
    egui::Key::Num7,
    egui::Key::Num8,
    egui::Key::Num9,
];

/// What `key` does for this live kind.
///
/// A live video: Space plays or pauses, Home restarts, Left and Right seek ∓/± 5 s, B or "." is
/// black.
/// PageUp, PageDown, 1–9, T, G and A are ignored (`None`). A song keeps the slide map, and A
/// toggles auto. Enter is the centre action for both maps: a deck, an image and an announcement
/// use the song map.
pub(in crate::app) fn key_action(target: KeyTarget, key: egui::Key) -> Option<KeyAction> {
    match target {
        KeyTarget::Video => match key {
            egui::Key::Enter => Some(KeyAction::Centre),
            egui::Key::Space => Some(KeyAction::Video(VideoCommand::PlayPause)),
            egui::Key::Home => Some(KeyAction::Video(VideoCommand::Restart)),
            egui::Key::ArrowLeft => Some(KeyAction::Video(VideoCommand::SeekBy(-5_000))),
            egui::Key::ArrowRight => Some(KeyAction::Video(VideoCommand::SeekBy(5_000))),
            // "." is what a slide clicker's blank button sends.
            egui::Key::B | egui::Key::Period => Some(KeyAction::Command(Command::ToggleBlack)),
            egui::Key::PageUp
            | egui::Key::PageDown
            | egui::Key::Num1
            | egui::Key::Num2
            | egui::Key::Num3
            | egui::Key::Num4
            | egui::Key::Num5
            | egui::Key::Num6
            | egui::Key::Num7
            | egui::Key::Num8
            | egui::Key::Num9
            | egui::Key::T
            | egui::Key::G
            | egui::Key::A => None,
            _ => None,
        },
        KeyTarget::Song => match key {
            egui::Key::Enter => Some(KeyAction::Centre),
            egui::Key::ArrowRight | egui::Key::Space | egui::Key::PageDown => {
                Some(KeyAction::Command(Command::Next))
            }
            egui::Key::ArrowLeft | egui::Key::PageUp => Some(KeyAction::Command(Command::Previous)),
            // "." is what a slide clicker's blank button sends.
            egui::Key::B | egui::Key::Period => Some(KeyAction::Command(Command::ToggleBlack)),
            egui::Key::T => Some(KeyAction::Command(Command::ToggleClearText)),
            egui::Key::G => Some(KeyAction::Command(Command::ToggleClearBackground)),
            egui::Key::Num1 => Some(KeyAction::Command(Command::GoToSection(0))),
            egui::Key::Num2 => Some(KeyAction::Command(Command::GoToSection(1))),
            egui::Key::Num3 => Some(KeyAction::Command(Command::GoToSection(2))),
            egui::Key::Num4 => Some(KeyAction::Command(Command::GoToSection(3))),
            egui::Key::Num5 => Some(KeyAction::Command(Command::GoToSection(4))),
            egui::Key::Num6 => Some(KeyAction::Command(Command::GoToSection(5))),
            egui::Key::Num7 => Some(KeyAction::Command(Command::GoToSection(6))),
            egui::Key::Num8 => Some(KeyAction::Command(Command::GoToSection(7))),
            egui::Key::Num9 => Some(KeyAction::Command(Command::GoToSection(8))),
            // Auto is hidden for now (01-shell/06-bars): A does nothing while it is.
            egui::Key::A if super::view::AUTO_SHOWN => Some(KeyAction::Auto),
            _ => None,
        },
    }
}

/// The F keys of the menu bar, plus F7, which is a menu entry and not a bar button. F1 opens
/// the shortcuts page. F2 clears the text, F3 blacks the output out and
/// F4 clears the background, like T, B and G. A live video takes F3 only, as it takes B only.
/// F6 stops the announcements and F5 freezes the output, whatever is live. F7 shows or hides
/// the output window, whatever is live. F8 takes everything off the output, whatever is live.
pub(in crate::app) fn function_key_action(target: KeyTarget, key: egui::Key) -> Option<KeyAction> {
    match (target, key) {
        (_, egui::Key::F1) => Some(KeyAction::Shortcuts),
        (_, egui::Key::F3) => Some(KeyAction::Command(Command::ToggleBlack)),
        (_, egui::Key::F5) => Some(KeyAction::Freeze),
        (_, egui::Key::F6) => Some(KeyAction::StopAnnouncements),
        (_, egui::Key::F7) => Some(KeyAction::ToggleProjection),
        (_, egui::Key::F8) => Some(KeyAction::Reset),
        (KeyTarget::Song, egui::Key::F2) => Some(KeyAction::Command(Command::ToggleClearText)),
        (KeyTarget::Song, egui::Key::F4) => {
            Some(KeyAction::Command(Command::ToggleClearBackground))
        }
        _ => None,
    }
}

const FUNCTION_KEYS: [egui::Key; 8] = [
    egui::Key::F1,
    egui::Key::F2,
    egui::Key::F3,
    egui::Key::F4,
    egui::Key::F5,
    egui::Key::F6,
    egui::Key::F7,
    egui::Key::F8,
];

/// Keys eaten so a scroll area never sees them.
///
/// Home is one of them only while a video is live: that key restarts, and a scroll area would
/// otherwise jump to the top. A is eaten for both kinds (auto, or ignored).
fn consumed_keys(video_live: bool) -> impl Iterator<Item = egui::Key> {
    COMMAND_KEYS
        .into_iter()
        .chain(std::iter::once(egui::Key::A))
        .chain(video_live.then_some(egui::Key::Home))
}

/// Command keys pressed this frame, with no modifiers and no key repeat.
///
/// Called before the slide list is drawn, and the keys are consumed here so a scroll area never
/// sees them. `enabled` is false while a modal, confirm, prompt or popup is open. Escape is
/// also left alone when a widget has focus. Enter becomes [`KeyAction::Centre`] only when
/// `enabled` and nothing has keyboard focus, and only with no modifiers: egui presses a focused
/// button with Enter, and Shift/Alt+Enter are left in the events. `video_live` selects the video
/// map. The F keys of the menu bar are included ([`function_key_action`]).
/// The live song's slide keys, which work even while a text box has the focus (05-song/05):
/// Alt + ↓ / ↑ always, and Page Down / Up while a text edit is focused (unfocused, those go
/// through [`take_commands`]). They are consumed here, before any text edit sees them. Repeats
/// are dropped, like the other command keys. Nothing while a video is live.
pub(in crate::app) fn take_slide_keys(ui: &mut egui::Ui, video_live: bool) -> Vec<Command> {
    if video_live {
        return Vec::new();
    }
    let text_focused = ui.ctx().text_edit_focused();
    ui.input_mut(|input| {
        let mut commands = Vec::new();
        input.events.retain(|event| {
            let egui::Event::Key {
                key,
                pressed,
                repeat,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            let Some(command) = slide_key(*key, *modifiers, text_focused) else {
                return true;
            };
            if *pressed && !*repeat {
                commands.push(command);
            }
            false
        });
        commands
    })
}

/// F3, consumed before any widget, a text field, a dialog or a menu sees it. Repeats drop.
pub(in crate::app) fn take_black(ui: &mut egui::Ui) -> bool {
    ui.input_mut(|input| {
        let mut hit = false;
        input.events.retain(|event| {
            let egui::Event::Key {
                key: egui::Key::F3,
                pressed,
                repeat,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            if modifiers.is_none() {
                if *pressed && !*repeat {
                    hit = true;
                }
                return false;
            }
            true
        });
        hit
    })
}

/// The slide a key moves to: see [`take_slide_keys`].
fn slide_key(key: egui::Key, modifiers: egui::Modifiers, text_focused: bool) -> Option<Command> {
    let alt_only = modifiers.alt && !modifiers.ctrl && !modifiers.shift && !modifiers.command;
    match key {
        egui::Key::ArrowDown if alt_only => Some(Command::Next),
        egui::Key::ArrowUp if alt_only => Some(Command::Previous),
        egui::Key::PageDown if text_focused && modifiers.is_none() => Some(Command::Next),
        egui::Key::PageUp if text_focused && modifiers.is_none() => Some(Command::Previous),
        _ => None,
    }
}

/// The F keys alone, for when a search has the keyboard: the letters, the arrows and Enter are
/// its own.
pub(in crate::app) fn take_f_keys(ui: &mut egui::Ui, video_live: bool) -> Vec<KeyAction> {
    let target = if video_live {
        KeyTarget::Video
    } else {
        KeyTarget::Song
    };
    let mut actions = Vec::new();
    ui.input_mut(|input| {
        for key in FUNCTION_KEYS {
            let pressed = input.events.iter().any(|event| {
                matches!(event, egui::Event::Key { key: other, pressed: true, repeat: false, modifiers, .. }
                    if *other == key && modifiers.is_none())
            });
            if pressed {
                actions.extend(function_key_action(target, key));
            }
            input.consume_key(egui::Modifiers::NONE, key);
        }
    });
    actions
}

pub(in crate::app) fn take_commands(
    ui: &mut egui::Ui,
    enabled: bool,
    video_live: bool,
) -> Vec<KeyAction> {
    let target = if video_live {
        KeyTarget::Video
    } else {
        KeyTarget::Song
    };
    // Read focus outside the input lock. A text field, a button or any other widget.
    let nothing_focused = ui.memory(|mem| mem.focused().is_none());
    let text_focused = ui.ctx().text_edit_focused();
    let centre_enter = enabled && nothing_focused;
    let actions = ui.input(|input| {
        input
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } if modifiers.is_none() => {
                    if *key == egui::Key::Enter && !centre_enter {
                        None
                    } else {
                        key_action(target, *key).or_else(|| function_key_action(target, *key))
                    }
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    });
    let mut actions = actions;
    if !text_focused
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::A))
    {
        actions.push(KeyAction::SelectAll);
    }
    // Before the slide keys, which would otherwise read these arrows as their own.
    if enabled && !text_focused {
        for (key, forward) in [(egui::Key::ArrowRight, true), (egui::Key::ArrowLeft, false)] {
            let pressed = ui.input(|input| {
                input.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::Key { key: pressed, pressed: true, repeat: false, modifiers, .. }
                            if *pressed == key && modifiers.command && !modifiers.alt && !modifiers.shift
                    )
                })
            });
            if ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, key)) && pressed {
                actions.push(KeyAction::OpenItem { forward });
            }
        }
    }
    // egui would move the focus with an arrow that changes the slide.
    let across = [egui::Key::ArrowLeft, egui::Key::ArrowRight];
    if enabled
        && !text_focused
        && ui.input(|input| across.iter().any(|key| input.key_pressed(*key)))
    {
        ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    }
    ui.input_mut(|input| {
        for key in consumed_keys(video_live) {
            input.consume_key(egui::Modifiers::NONE, key);
        }
        if centre_enter {
            // `consume_key` ignores extra Shift and Alt. Enter must match no modifiers,
            // so a chord stays for whoever owns it.
            input.events.retain(|event| {
                !matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Enter,
                        pressed: true,
                        modifiers,
                        ..
                    } if modifiers.is_none()
                )
            });
        }
        for key in FUNCTION_KEYS {
            input.consume_key(egui::Modifiers::NONE, key);
        }
        if enabled && nothing_focused {
            input.consume_key(egui::Modifiers::NONE, egui::Key::Escape);
        }
    });
    actions
}

pub(in crate::app) fn apply_command(
    shared: &Mutex<Shared>,
    command: Command,
    ctx: &egui::Context,
    output_id: egui::ViewportId,
) {
    let repaint = with_shared(shared, |shared| {
        shared.remote_dirty = true;
        if command == Command::ToggleBlack {
            return toggle_black(shared);
        }
        if shared.live.is_none() {
            return false;
        }
        let (changed, before, after, moved) = {
            let live = shared.live.as_mut().expect("live item");
            let before = live.output();
            let before_pos = live.position();
            let changed = live.apply(command);
            let moved = live.position() != before_pos;
            (changed, before, live.output(), moved)
        };
        if moved {
            // A manual move, or the Next auto mode just applied, starts this slide's clock.
            // Black and the clear flags do not: the slide on the output is the same.
            shared.auto.resync(Instant::now());
        }
        if before != after {
            retarget(shared, after);
        }
        if changed {
            shared.state_dirty = true;
        }
        changed
    });
    if repaint {
        ctx.request_repaint_of(egui::ViewportId::ROOT);
        ctx.request_repaint_of(output_id);
    }
}

fn toggle_black(shared: &mut Shared) -> bool {
    if !anything_on_output(shared) {
        return false;
    }
    if let Some(live) = shared.live.as_mut() {
        live.apply(Command::ToggleBlack);
    } else {
        shared.idle_black = !shared.idle_black;
    }
    if shared.frozen {
        let wall = if output_blacked(shared) {
            patmos_core::OutputState::Black
        } else {
            shared.held.clone()
        };
        retarget_black(shared, wall);
    } else if let Some(live) = shared.live.as_ref() {
        retarget(shared, live.output());
    }
    shared.state_dirty = true;
    true
}

/// The Next that auto mode applies, then a fresh clock for the image or slide just shown.
///
/// A deck wraps to the first image when it loops, including a deck of one image, so this
/// resyncs whenever the step is accepted and not only when the index changes.
pub(in crate::app) fn apply_auto_step(
    shared: &Mutex<Shared>,
    ctx: &egui::Context,
    output_id: egui::ViewportId,
) -> bool {
    let moved = with_shared(shared, |shared| {
        shared.remote_dirty = true;
        let Some(live) = shared.live.as_mut() else {
            return false;
        };
        let before = live.output();
        let moved = live.apply_auto_next();
        if moved {
            shared.auto.resync(Instant::now());
        }
        let after = live.output();
        if before != after {
            retarget(shared, after);
        }
        if moved {
            shared.state_dirty = true;
        }
        moved
    });
    if moved {
        ctx.request_repaint_of(egui::ViewportId::ROOT);
        ctx.request_repaint_of(output_id);
    }
    moved
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_plain_key_the_app_answers_is_on_the_shortcuts_page_and_the_other_way_round() {
        for target in [super::KeyTarget::Song, super::KeyTarget::Video] {
            for key in eframe::egui::Key::ALL {
                let answered = super::key_action(target, *key)
                    .or_else(|| super::function_key_action(target, *key))
                    .is_some();
                let listed = crate::shortcuts::SHORTCUTS.iter().any(|line| {
                    let shown = match target {
                        super::KeyTarget::Song => line.song,
                        super::KeyTarget::Video => line.video,
                    };
                    shown.is_some() && line.keys.contains(key)
                });
                assert_eq!(answered, listed, "{key:?} {target:?}");
            }
        }
    }

    use eframe::egui;
    use patmos_core::Command;

    use super::{
        KeyAction, KeyTarget, consumed_keys, function_key_action, key_action, slide_key,
        take_slide_keys,
    };
    use crate::app::live::VideoCommand;

    fn key(key: egui::Key, modifiers: egui::Modifiers, repeat: bool) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat,
            modifiers,
        }
    }

    #[test]
    fn alt_arrows_and_page_keys_move_the_live_song() {
        let alt = egui::Modifiers::ALT;
        let none = egui::Modifiers::NONE;
        for focused in [false, true] {
            assert_eq!(
                slide_key(egui::Key::ArrowDown, alt, focused),
                Some(Command::Next)
            );
            assert_eq!(
                slide_key(egui::Key::ArrowUp, alt, focused),
                Some(Command::Previous)
            );
        }
        assert_eq!(
            slide_key(egui::Key::PageDown, none, true),
            Some(Command::Next)
        );
        assert_eq!(
            slide_key(egui::Key::PageUp, none, true),
            Some(Command::Previous)
        );
        // Unfocused, Page Down / Up go through `take_commands`, like every other key.
        assert_eq!(slide_key(egui::Key::PageDown, none, false), None);
        // Plain arrows stay with the text edit; Alt + ← / → jumps by word on a Mac.
        assert_eq!(slide_key(egui::Key::ArrowDown, none, true), None);
        assert_eq!(slide_key(egui::Key::ArrowRight, alt, true), None);
        assert_eq!(
            slide_key(egui::Key::ArrowDown, alt | egui::Modifiers::SHIFT, true),
            None
        );
    }

    /// The lyrics box has the focus: Alt + ↓ and Page Down still move the live song, and the
    /// text edit never sees them. A repeat is consumed but does nothing.
    #[test]
    fn the_slide_keys_work_with_a_text_box_focused() {
        let ctx = egui::Context::default();
        let mut text = String::from("Verso\nlinha");
        let edit_id = egui::Id::unique("lyrics");
        let mut commands = Vec::new();
        let events = [
            Vec::new(),
            vec![
                key(egui::Key::ArrowDown, egui::Modifiers::ALT, false),
                key(egui::Key::ArrowDown, egui::Modifiers::ALT, true),
                key(egui::Key::PageDown, egui::Modifiers::NONE, false),
                key(egui::Key::PageUp, egui::Modifiers::NONE, false),
            ],
        ];
        let mut cursor = None;
        for (frame, events) in events.into_iter().enumerate() {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                commands.extend(take_slide_keys(ui, false));
                let output = egui::TextEdit::multiline(&mut text).id(edit_id).show(ui);
                if frame == 0 {
                    ui.memory_mut(|memory| memory.request_focus(edit_id));
                }
                cursor = output.cursor_range;
            })
            .drop_without_applying_deltas();
            if frame == 0 {
                assert!(ctx.text_edit_focused() || ctx.memory(|m| m.has_focus(edit_id)));
            }
        }
        assert_eq!(commands, [Command::Next, Command::Next, Command::Previous]);
        assert_eq!(text, "Verso\nlinha");
    }

    #[test]
    fn the_slide_keys_do_nothing_while_a_video_is_live() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            events: vec![key(egui::Key::ArrowDown, egui::Modifiers::ALT, false)],
            ..Default::default()
        };
        let mut commands = Vec::new();
        ctx.run_ui(input, |ui| commands = take_slide_keys(ui, true))
            .drop_without_applying_deltas();
        assert!(commands.is_empty());
    }

    #[test]
    fn the_a_key_does_nothing_while_auto_is_hidden() {
        if !super::super::view::AUTO_SHOWN {
            for target in [KeyTarget::Song, KeyTarget::Video] {
                assert_eq!(key_action(target, egui::Key::A), None);
            }
        }
    }

    #[test]
    fn key_mapping_follows_the_live_kind() {
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::Space),
            Some(KeyAction::Command(Command::Next))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::ArrowRight),
            Some(KeyAction::Command(Command::Next))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::PageDown),
            Some(KeyAction::Command(Command::Next))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::ArrowLeft),
            Some(KeyAction::Command(Command::Previous))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::PageUp),
            Some(KeyAction::Command(Command::Previous))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::B),
            Some(KeyAction::Command(Command::ToggleBlack))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::T),
            Some(KeyAction::Command(Command::ToggleClearText))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::G),
            Some(KeyAction::Command(Command::ToggleClearBackground))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::Num1),
            Some(KeyAction::Command(Command::GoToSection(0)))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::Num9),
            Some(KeyAction::Command(Command::GoToSection(8)))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::A),
            super::super::view::AUTO_SHOWN.then_some(KeyAction::Auto)
        );
        assert_eq!(key_action(KeyTarget::Song, egui::Key::Home), None);

        assert_eq!(
            key_action(KeyTarget::Video, egui::Key::Space),
            Some(KeyAction::Video(VideoCommand::PlayPause))
        );
        assert_eq!(
            key_action(KeyTarget::Video, egui::Key::Home),
            Some(KeyAction::Video(VideoCommand::Restart))
        );
        assert_eq!(
            key_action(KeyTarget::Video, egui::Key::ArrowLeft),
            Some(KeyAction::Video(VideoCommand::SeekBy(-5_000)))
        );
        assert_eq!(
            key_action(KeyTarget::Video, egui::Key::ArrowRight),
            Some(KeyAction::Video(VideoCommand::SeekBy(5_000)))
        );
        assert_eq!(
            key_action(KeyTarget::Video, egui::Key::B),
            Some(KeyAction::Command(Command::ToggleBlack))
        );
        for key in [
            egui::Key::PageUp,
            egui::Key::PageDown,
            egui::Key::Num1,
            egui::Key::Num2,
            egui::Key::Num3,
            egui::Key::Num4,
            egui::Key::Num5,
            egui::Key::Num6,
            egui::Key::Num7,
            egui::Key::Num8,
            egui::Key::Num9,
            egui::Key::T,
            egui::Key::G,
            egui::Key::A,
        ] {
            assert_eq!(key_action(KeyTarget::Video, key), None, "{key:?}");
        }

        assert!(consumed_keys(true).any(|key| key == egui::Key::Home));
        assert!(!consumed_keys(false).any(|key| key == egui::Key::Home));
        assert!(consumed_keys(true).any(|key| key == egui::Key::PageDown));
        assert!(consumed_keys(false).any(|key| key == egui::Key::A));
    }

    #[test]
    fn function_keys_match_the_letter_keys() {
        for target in [KeyTarget::Song, KeyTarget::Video] {
            assert_eq!(
                function_key_action(target, egui::Key::F1),
                Some(KeyAction::Shortcuts),
                "{target:?}"
            );
            assert_eq!(key_action(target, egui::Key::F1), None);
        }
        for (key, letter) in [
            (egui::Key::F2, egui::Key::T),
            (egui::Key::F3, egui::Key::B),
            (egui::Key::F4, egui::Key::G),
        ] {
            assert_eq!(
                function_key_action(KeyTarget::Song, key),
                key_action(KeyTarget::Song, letter),
                "{key:?}"
            );
            assert_eq!(
                function_key_action(KeyTarget::Video, key),
                key_action(KeyTarget::Video, letter),
                "{key:?} on a video"
            );
            assert_eq!(
                key_action(KeyTarget::Song, key),
                None,
                "{key:?} is not a letter key"
            );
        }
        // F5 freezes the output, for a song and for a video alike, and is no letter key.
        for target in [KeyTarget::Song, KeyTarget::Video] {
            assert_eq!(
                function_key_action(target, egui::Key::F5),
                Some(KeyAction::Freeze)
            );
        }
        assert_eq!(key_action(KeyTarget::Song, egui::Key::F5), None);
        // F6 stops the announcements, for a song and for a video alike.
        for target in [KeyTarget::Song, KeyTarget::Video] {
            assert_eq!(
                function_key_action(target, egui::Key::F6),
                Some(KeyAction::StopAnnouncements)
            );
        }
        assert_eq!(key_action(KeyTarget::Song, egui::Key::F6), None);
        // F8 takes everything off the output, for a song and for a video alike.
        for target in [KeyTarget::Song, KeyTarget::Video] {
            assert_eq!(
                function_key_action(target, egui::Key::F8),
                Some(KeyAction::Reset),
                "{target:?}"
            );
            assert_eq!(
                key_action(target, egui::Key::F8),
                None,
                "{target:?}: F8 is not a song or video command"
            );
        }
    }

    #[test]
    fn f7_toggles_the_output_for_a_song_and_for_a_video() {
        for target in [KeyTarget::Song, KeyTarget::Video] {
            assert_eq!(
                function_key_action(target, egui::Key::F7),
                Some(KeyAction::ToggleProjection),
                "{target:?}"
            );
            assert_eq!(
                key_action(target, egui::Key::F7),
                None,
                "{target:?}: F7 is not a song or video command"
            );
        }
    }

    fn pressed(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn taken(video: bool) -> Vec<KeyAction> {
        let ctx = egui::Context::default();
        let mut got = Vec::new();
        ctx.run_ui(
            egui::RawInput {
                events: vec![
                    pressed(egui::Key::F1),
                    pressed(egui::Key::F2),
                    pressed(egui::Key::F3),
                    pressed(egui::Key::F4),
                    pressed(egui::Key::F8),
                ],
                ..Default::default()
            },
            |ui| got = super::take_commands(ui, true, video),
        )
        .drop_without_applying_deltas();
        got
    }

    #[test]
    fn take_commands_reads_the_f_keys() {
        assert_eq!(
            taken(false),
            vec![
                KeyAction::Shortcuts,
                KeyAction::Command(Command::ToggleClearText),
                KeyAction::Command(Command::ToggleBlack),
                KeyAction::Command(Command::ToggleClearBackground),
                KeyAction::Reset,
            ]
        );
        assert_eq!(
            taken(true),
            vec![
                KeyAction::Shortcuts,
                KeyAction::Command(Command::ToggleBlack),
                KeyAction::Reset,
            ]
        );
    }

    #[test]
    fn f8_clears_everything_and_is_eaten() {
        let press = |video: bool| {
            let ctx = egui::Context::default();
            let mut got = Vec::new();
            let mut left = Vec::new();
            ctx.run_ui(
                egui::RawInput {
                    events: vec![pressed(egui::Key::F8)],
                    ..Default::default()
                },
                |ui| {
                    got = super::take_commands(ui, true, video);
                    left = ui.input(|input| input.events.clone());
                },
            )
            .drop_without_applying_deltas();
            (got, left)
        };
        for video in [false, true] {
            let (got, left) = press(video);
            assert_eq!(got, vec![KeyAction::Reset], "video: {video}");
            assert!(
                !left.iter().any(|event| matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::F8,
                        ..
                    }
                )),
                "a scroll area never sees F8"
            );
        }
    }

    #[test]
    fn f6_stops_the_announcements_and_is_eaten() {
        let press = |video: bool| {
            let ctx = egui::Context::default();
            let mut got = Vec::new();
            let mut left = Vec::new();
            ctx.run_ui(
                egui::RawInput {
                    events: vec![pressed(egui::Key::F6)],
                    ..Default::default()
                },
                |ui| {
                    got = super::take_commands(ui, true, video);
                    left = ui.input(|input| input.events.clone());
                },
            )
            .drop_without_applying_deltas();
            (got, left)
        };
        for video in [false, true] {
            let (got, left) = press(video);
            assert_eq!(got, vec![KeyAction::StopAnnouncements], "video: {video}");
            assert!(
                !left.iter().any(|event| matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::F6,
                        ..
                    }
                )),
                "a scroll area never sees F6"
            );
        }
    }

    fn enter_left(video: bool, focus_field: bool) -> (Vec<KeyAction>, Vec<egui::Event>) {
        let ctx = egui::Context::default();
        if focus_field {
            // The field is focused on the previous frame, the way search, the edit box and
            // rename are. This frame does not draw it, so the field itself does not eat Enter.
            ctx.run_ui(egui::RawInput::default(), |ui| {
                let mut text = String::new();
                let response = ui.add(egui::TextEdit::singleline(&mut text).id_salt("search"));
                ui.memory_mut(|mem| mem.request_focus(response.id));
            })
            .drop_without_applying_deltas();
        }
        let mut got = Vec::new();
        let mut left = Vec::new();
        ctx.run_ui(
            egui::RawInput {
                events: vec![pressed(egui::Key::Enter)],
                ..Default::default()
            },
            |ui| {
                got = super::take_commands(ui, true, video);
                left = ui.input(|input| input.events.clone());
            },
        )
        .drop_without_applying_deltas();
        (got, left)
    }

    fn enter_remains(events: &[egui::Event]) -> bool {
        events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::Enter,
                    ..
                }
            )
        })
    }

    #[test]
    fn enter_is_the_centre_action_and_a_text_field_keeps_it() {
        // A deck, an image and an announcement use the song map. A video has its own.
        // Space, the arrows, PageUp/PageDown and 1–9 stay what they are today.
        for target in [KeyTarget::Song, KeyTarget::Video] {
            assert_eq!(
                key_action(target, egui::Key::Enter),
                Some(KeyAction::Centre),
                "{target:?}"
            );
        }
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::Space),
            Some(KeyAction::Command(Command::Next))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::ArrowRight),
            Some(KeyAction::Command(Command::Next))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::ArrowLeft),
            Some(KeyAction::Command(Command::Previous))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::PageDown),
            Some(KeyAction::Command(Command::Next))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::PageUp),
            Some(KeyAction::Command(Command::Previous))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::Num1),
            Some(KeyAction::Command(Command::GoToSection(0)))
        );
        assert_eq!(
            key_action(KeyTarget::Song, egui::Key::Num9),
            Some(KeyAction::Command(Command::GoToSection(8)))
        );
        assert_eq!(
            key_action(KeyTarget::Video, egui::Key::Space),
            Some(KeyAction::Video(VideoCommand::PlayPause))
        );
        assert_eq!(
            key_action(KeyTarget::Video, egui::Key::ArrowLeft),
            Some(KeyAction::Video(VideoCommand::SeekBy(-5_000)))
        );
        assert_eq!(
            key_action(KeyTarget::Video, egui::Key::ArrowRight),
            Some(KeyAction::Video(VideoCommand::SeekBy(5_000)))
        );
        assert_eq!(key_action(KeyTarget::Video, egui::Key::PageDown), None);
        assert_eq!(key_action(KeyTarget::Video, egui::Key::Num1), None);

        for video in [false, true] {
            let (got, left) = enter_left(video, false);
            assert_eq!(got, vec![KeyAction::Centre], "video: {video}");
            assert!(
                !enter_remains(&left),
                "a scroll area never sees Enter, video: {video}"
            );
            let (got, left) = enter_left(video, true);
            assert!(
                got.is_empty(),
                "a text field keeps Enter, video: {video}, got {got:?}"
            );
            assert!(
                enter_remains(&left),
                "Enter stays in the field, video: {video}"
            );
        }
    }

    fn press(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    /// Enter this frame, with `enabled` and no widget drawn, so focus is whatever the context has.
    fn enter_taken(
        video: bool,
        enabled: bool,
        event: egui::Event,
    ) -> (Vec<KeyAction>, Vec<egui::Event>) {
        let ctx = egui::Context::default();
        let mut got = Vec::new();
        let mut left = Vec::new();
        ctx.run_ui(
            egui::RawInput {
                events: vec![event],
                ..Default::default()
            },
            |ui| {
                got = super::take_commands(ui, enabled, video);
                left = ui.input(|input| input.events.clone());
            },
        )
        .drop_without_applying_deltas();
        (got, left)
    }

    #[test]
    fn enter_stays_when_commands_are_disabled() {
        for video in [false, true] {
            let (got, left) = enter_taken(video, false, pressed(egui::Key::Enter));
            assert!(
                !got.contains(&KeyAction::Centre),
                "a modal or menu keeps Enter, video: {video}, got {got:?}"
            );
            assert!(
                enter_remains(&left),
                "Enter stays in the events while commands are off, video: {video}"
            );
        }
    }

    #[test]
    fn enter_stays_when_a_button_has_focus() {
        let ctx = egui::Context::default();
        // Focused on the previous frame, the same way a confirm's Yes button is. This frame
        // does not draw it, so the button itself does not eat Enter before the gate runs.
        ctx.run_ui(egui::RawInput::default(), |ui| {
            let response = ui.add(egui::Button::new("Yes"));
            ui.memory_mut(|mem| mem.request_focus(response.id));
        })
        .drop_without_applying_deltas();
        let mut got = Vec::new();
        let mut left = Vec::new();
        ctx.run_ui(
            egui::RawInput {
                events: vec![pressed(egui::Key::Enter)],
                ..Default::default()
            },
            |ui| {
                assert!(
                    ui.memory(|mem| mem.focused().is_some()),
                    "the button still has keyboard focus"
                );
                got = super::take_commands(ui, true, false);
                left = ui.input(|input| input.events.clone());
            },
        )
        .drop_without_applying_deltas();
        assert!(
            !got.contains(&KeyAction::Centre),
            "a focused button keeps Enter, got {got:?}"
        );
        assert!(
            enter_remains(&left),
            "Enter stays so egui can press the focused button"
        );
    }

    #[test]
    fn shift_and_alt_enter_are_left_alone() {
        let shift = egui::Modifiers {
            shift: true,
            ..egui::Modifiers::NONE
        };
        let alt = egui::Modifiers {
            alt: true,
            ..egui::Modifiers::NONE
        };
        for modifiers in [shift, alt] {
            let (got, left) = enter_taken(false, true, press(egui::Key::Enter, modifiers));
            assert!(
                !got.contains(&KeyAction::Centre),
                "a modified Enter is not the centre action, got {got:?}"
            );
            assert!(enter_remains(&left), "Shift/Alt+Enter stays in the events");
        }
    }
}
