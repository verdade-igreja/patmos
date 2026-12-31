use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};

use super::checklist::CHECK_ITEM_H;
use super::*;

fn kinds(sections: &[bool]) -> Vec<RowShape> {
    // Nothing is folded here: every row is placed, which is what these tests assume.
    let shapes = shapes(sections, false, &[]);
    assert!(
        shapes.iter().all(|shape| shape.visible),
        "nothing is folded, so every row is placed"
    );
    shapes
}

#[test]
fn an_arrow_steps_one_row_and_stops_at_the_ends() {
    assert_eq!(step_index(5, 0, true), None);
    assert_eq!(step_index(5, 0, false), Some(1));
    assert_eq!(step_index(5, 4, false), None);
    assert_eq!(step_index(5, 4, true), Some(3));
    assert_eq!(step_index(0, 0, true), None);
}

#[test]
fn an_arrow_carries_an_item_across_a_header() {
    // [section A, a1, section B, b1]: a1 steps down over B and now sits after it.
    let sections = [true, false, true, false];
    let to = step_index(sections.len(), 1, false).unwrap();
    assert_eq!(to, 2);
    let mut order = vec!["A", "a1", "B", "b1"];
    let item = order.remove(1);
    order.insert(to, item);
    assert_eq!(order, ["A", "B", "a1", "b1"]);
    // And up again, over the header, goes back.
    assert_eq!(step_index(sections.len(), 2, true), Some(1));
}

#[test]
fn a_drop_on_a_header_goes_first_inside_it() {
    // [A, a1, a2, B, b1, b2]; drag b2 onto A.
    let sections = [true, false, false, true, false, false];
    assert_eq!(drop_index(&sections, 5, DropAt::Into(0)), Some(1));
    // Drag a1 onto B: it ends first inside B (a1 leaves, B moves up one).
    assert_eq!(drop_index(&sections, 1, DropAt::Into(3)), Some(3));
    // Dropping an item on its own header, with the header right above, changes nothing.
    assert_eq!(drop_index(&sections, 1, DropAt::Into(0)), None);
}

#[test]
fn a_drop_between_rows_goes_there_and_across_a_header_changes_the_section() {
    let sections = [true, false, false, true, false];
    // a2 before b1 (index 4): lands at 3, between B and b1, so it joins B.
    assert_eq!(drop_index(&sections, 2, DropAt::Before(4)), Some(3));
    // b1 before a1: joins A.
    assert_eq!(drop_index(&sections, 4, DropAt::Before(1)), Some(1));
    assert_eq!(drop_index(&sections, 1, DropAt::End), Some(4));
    // In place, or just after itself: no move.
    assert_eq!(drop_index(&sections, 2, DropAt::Before(2)), None);
    assert_eq!(drop_index(&sections, 2, DropAt::Before(3)), None);
    assert_eq!(drop_index(&sections, 4, DropAt::End), None);
}

#[test]
fn a_section_dropped_on_a_header_goes_before_it() {
    let sections = [true, false, true, false];
    assert_eq!(drop_index(&sections, 2, DropAt::Into(0)), Some(0));
    assert_eq!(drop_index(&sections, 0, DropAt::Into(2)), Some(1));
}

#[test]
fn add_rows_show_by_the_visibility_rules() {
    let adds = |sections: &[bool], locked: bool, folded: &[bool]| -> Vec<bool> {
        shapes(sections, locked, folded)
            .iter()
            .map(|shape| shape.add)
            .collect()
    };
    // Montar: each open section ends with one, after its last item or its empty header.
    let sections = [true, false, false, true, false, true];
    assert_eq!(
        adds(&sections, false, &[]),
        [false, false, true, false, true, true]
    );
    // A folded section has none; its neighbours keep theirs.
    assert_eq!(
        adds(&sections, false, &[false, false, false, true]),
        [false, false, true, false, false, true]
    );
    // Rodar has none.
    assert!(adds(&sections, true, &[]).iter().all(|add| !add));
    // Loose items before the first header belong to no section and get none.
    assert_eq!(adds(&[false, true], false, &[]), [false, true]);
    // The loose row: only with no section and an open run order (free list, empty event).
    assert!(loose_visible(&[false, false], false));
    assert!(loose_visible(&[], false));
    assert!(!loose_visible(&[false, true], false));
    assert!(!loose_visible(&[false], true));
}

#[test]
fn rows_after_a_header_are_indented_and_a_loose_row_is_not() {
    let shapes = kinds(&[false, true, false, false, true, false]);
    let indented: Vec<bool> = shapes.iter().map(|shape| shape.indented).collect();
    assert_eq!(indented, [false, false, true, true, false, true]);
}

#[test]
fn an_arrow_steps_over_the_rows_a_folded_section_hides() {
    // [A folded, a1, a2, B, b1]
    let visible = [true, false, false, true, true];
    assert_eq!(step_visible(&visible, 0, false), Some(3));
    assert_eq!(step_visible(&visible, 3, true), Some(0));
    assert_eq!(step_visible(&visible, 4, true), Some(3));
    assert_eq!(step_visible(&visible, 0, true), None);
    assert_eq!(step_visible(&visible, 4, false), None);
}

#[test]
fn a_folded_section_hides_its_items_and_keeps_the_header() {
    // A loose row, then A (folded, and the pointer is on it), its two items, then B and b1.
    let sections = [false, true, false, false, true, false];
    let folded = [false, true, false, false, false, false];
    let shaped = shapes(&sections, false, &folded);
    let visible: Vec<bool> = shaped.iter().map(|shape| shape.visible).collect();
    assert_eq!(visible, [true, true, false, false, true, true]);
    // The folded A has no add row; B's follows its last item.
    let adds: Vec<bool> = shaped.iter().map(|shape| shape.add).collect();
    assert_eq!(adds, [false, false, false, false, false, true]);
    let closed = shapes(&[true, true], false, &[true, false]);
    assert!(closed[0].visible && closed[1].visible);
}

#[test]
fn a_folded_header_stays_put_and_its_items_are_not_placed() {
    let metrics = Metrics::new(1.0);
    let origin = Pos2::new(10.0, 60.0);
    let sections = [true, false, true, false];
    let open = place(&kinds(&sections), false, origin, 232.0, metrics);
    let folded = place(
        &shapes(&sections, false, &[true, false, false, false]),
        false,
        origin,
        232.0,
        metrics,
    );
    // [A folded, a1 hidden, B, b1]. The header is the same rectangle either way.
    assert_eq!(
        folded.rows,
        [
            Placed {
                index: 0,
                row: Rect::from_min_size(Pos2::new(10.0, 91.0), Vec2::new(232.0, 28.0)),
                add: None,
            },
            Placed {
                index: 2,
                row: Rect::from_min_size(Pos2::new(10.0, 122.0), Vec2::new(232.0, 28.0)),
                add: None,
            },
            Placed {
                index: 3,
                row: Rect::from_min_size(Pos2::new(24.0, 153.0), Vec2::new(218.0, 32.0)),
                add: Some(Rect::from_min_size(
                    Pos2::new(24.0, 188.0),
                    Vec2::new(218.0, 26.0),
                )),
            },
        ]
    );
    assert_eq!(folded.rows[0].row, open.rows[0].row);
    assert_eq!(folded.rows[0].row.height(), open.rows[2].row.height());
    // An empty section keeps its header when folded, and loses its add row.
    let origin = Pos2::ZERO;
    let open_empty = place(&kinds(&[true]), false, origin, 200.0, metrics);
    let folded_empty = place(
        &shapes(&[true], false, &[true]),
        false,
        origin,
        200.0,
        metrics,
    );
    assert!(open_empty.rows[0].add.is_some());
    assert_eq!(folded_empty.rows[0].row, open_empty.rows[0].row);
    assert_eq!(folded_empty.rows[0].add, None);
}

#[test]
fn a_drop_on_a_folded_header_targets_that_section() {
    // [A folded, a1 hidden, B, b1]. Only the rows that show are targets.
    let metrics = Metrics::new(1.0);
    let sections = [true, false, true, false];
    let placed = place(
        &shapes(&sections, false, &[true, false, false, false]),
        false,
        Pos2::ZERO,
        200.0,
        metrics,
    );
    let shown: Vec<usize> = placed.rows.iter().map(|row| row.index).collect();
    assert_eq!(shown, [0, 2, 3]);
    let header = placed.rows[0].row;
    assert_eq!(
        drop_at(&placed.rows, &sections, false, header.center()),
        DropAt::Into(0)
    );
    // The lower half of the header is still the section, not the hidden item.
    assert_eq!(
        drop_at(
            &placed.rows,
            &sections,
            false,
            Pos2::new(header.center().x, header.bottom() - 1.0),
        ),
        DropAt::Into(0)
    );
    // B is the second placed row and the third row of the list: the index is the list's.
    assert_eq!(
        drop_at(&placed.rows, &sections, false, placed.rows[1].row.center()),
        DropAt::Into(2)
    );
    // The gap where the hidden item would be is not a target: it is before B.
    let between = Pos2::new(
        header.center().x,
        (header.bottom() + placed.rows[1].row.top()) * 0.5,
    );
    assert_eq!(
        drop_at(&placed.rows, &sections, false, between),
        DropAt::Before(2)
    );
    // b1 dropped on the folded header ends up first inside A.
    assert_eq!(drop_index(&sections, 3, DropAt::Into(0)), Some(1));
}

#[test]
fn rectangles_do_not_move_when_a_row_is_added() {
    let metrics = Metrics::new(1.0);
    let origin = Pos2::new(10.0, 60.0);
    let before = place(&kinds(&[true, false, false]), false, origin, 232.0, metrics);
    let after = place(
        &kinds(&[true, false, false, false]),
        false,
        origin,
        232.0,
        metrics,
    );
    assert_eq!(
        before.rows.len(),
        3,
        "every row is placed while nothing is folded"
    );
    assert_eq!(
        before
            .rows
            .iter()
            .map(|placed| placed.index)
            .collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    // The rows stay put; only the section's add row moves down with its last item.
    let rects = |placement: &Placement| -> Vec<(usize, Rect)> {
        placement
            .rows
            .iter()
            .map(|placed| (placed.index, placed.row))
            .collect()
    };
    assert_eq!(rects(&before)[..], rects(&after)[..3]);
    let column = Rect::from_min_size(Pos2::new(0.0, 36.0), Vec2::new(252.0, 612.0));
    let laid = parts(column, metrics);
    assert_eq!(laid.toolbar.bottom(), laid.list.top());
    assert!(laid.list.height() > 0.0);
    // The "Tudo pronto" line closes the column. The checklist is in the bottom bar.
    assert_eq!(laid.list.bottom(), laid.ready.top());
    assert_eq!(laid.ready.bottom(), column.bottom());
}

#[test]
fn the_dots_stay_in_the_row_and_in_one_place_in_both_modes() {
    for scale in [0.75, 0.9, 1.0] {
        let metrics = Metrics::new(scale);
        for width in [200.0, 252.0, 400.0] {
            let row = Rect::from_min_size(
                Pos2::new(10.0, 100.0),
                Vec2::new(width * scale, metrics.px(RUN_SECTION_H)),
            );
            for montar in [true, false] {
                let header = row_parts(row, true, montar, true, metrics);
                let dots = header.dots.expect("a section has its \"⋯\" in both modes");
                assert!(row.contains_rect(dots), "scale {scale}, width {width}");
                let plus = header.plus.expect("a section keeps its \"+\" room");
                assert!(row.contains_rect(plus), "scale {scale}, width {width}");
                assert!(plus.right() <= dots.left());
                let item = row_parts(row, false, montar, false, metrics);
                assert_eq!(item.dots.is_some(), montar);
                if montar {
                    assert_eq!(item.dots, header.dots, "the \"⋯\" has one place");
                }
            }
        }
    }
}

#[test]
fn montar_ends_each_menu_with_up_down_and_remove_and_rodar_leaves_them_out() {
    let moves = Moves {
        up: Some(0),
        down: None,
    };
    let plain = Menu::default();
    let song = entries(Kind::Song, &plain, Some(moves));
    let actions: Vec<MenuAction> = song.iter().filter_map(|entry| entry.action).collect();
    assert_eq!(
        actions,
        [
            MenuAction::Rename,
            MenuAction::EditSong,
            MenuAction::ChooseBackground,
            MenuAction::MoveTo(0),
            MenuAction::MoveTo(0),
            MenuAction::Remove,
        ]
    );
    let moved: Vec<_> = song
        .iter()
        .filter(|entry| matches!(entry.action, Some(MenuAction::MoveTo(_))))
        .collect();
    assert!(moved[0].separator, "a hairline starts the editing group");
    assert!(moved[0].enabled);
    assert!(!moved[1].enabled, "nowhere to go down");
    assert_eq!(moved[0].key, Some(MOVE_UP_KEY));
    assert_eq!(moved[1].key, Some(MOVE_DOWN_KEY));
    let remove = song
        .iter()
        .find(|entry| entry.action == Some(MenuAction::Remove))
        .expect("remove");
    assert!(remove.danger && remove.enabled);
    assert!(
        !entries(Kind::Song, &Menu::default(), None)
            .iter()
            .any(|entry| matches!(
                entry.action,
                Some(MenuAction::MoveTo(_) | MenuAction::Remove)
            ))
    );
    assert!(
        entries(Kind::Song, &Menu::default(), None)
            .iter()
            .any(|entry| entry.action == Some(MenuAction::EditSong)),
        "Rodar keeps Editar música"
    );

    let header = section_entries(false, false, Some(moves));
    let actions: Vec<MenuAction> = header.iter().filter_map(|entry| entry.action).collect();
    assert_eq!(
        actions,
        [
            MenuAction::RenameSection,
            MenuAction::Pin,
            MenuAction::MoveTo(0),
            MenuAction::MoveTo(0),
            MenuAction::Remove,
        ]
    );
    assert!(header.iter().all(|entry| !entry.separator));
    assert!(section_entries(false, false, None).is_empty());
}

#[test]
fn a_fixed_header_menu_offers_to_take_the_pin_off() {
    let actions: Vec<MenuAction> = section_entries(false, true, None)
        .iter()
        .filter_map(|entry| entry.action)
        .collect();
    assert!(actions.is_empty(), "Rodar has no pin entry either way");
    let data = fixed_rows();
    let open = state(&data);
    let fixture = Fixture::new();
    open_sections(&fixture, &data);
    assert_eq!(
        pick_in_row(&fixture, &open, 0, MenuAction::Unpin),
        [Intent::Unpin(1)]
    );
    let fixture = Fixture::new();
    open_sections(&fixture, &data);
    assert_eq!(
        pick_in_row(&fixture, &open, 4, MenuAction::Pin),
        [Intent::Pin(5)]
    );
}

#[test]
fn the_pin_moves_no_rectangle() {
    let plain = rows();
    let fixed = fixed_rows();
    let fixture = Fixture::new();
    open_sections(&fixture, &plain);
    let before = fixture.settle(&state(&plain), None).placement;
    let after = fixture.settle(&state(&fixed), None).placement;
    for (before, after) in before.rows.iter().zip(&after.rows) {
        assert_eq!(before.row, after.row);
    }
}

#[test]
fn an_add_menu_lists_the_fixed_sections_this_run_order_lacks() {
    let fixture = Fixture::new();
    let data = rows();
    open_sections(&fixture, &data);
    let missing = [(9, "Boas-vindas".to_owned())];
    let mut open = state(&data);
    open.missing = &missing;
    let plus = fixture.settle(&open, None).placement.rows[4]
        .add
        .expect("the empty Pregação has its add row");
    assert!(fixture.click(&open, plus.center()).is_empty());
    let pad = fixture.metrics.space(patmos_kit::space::SM);
    let row_h = 30.0;
    let pos = Pos2::new(
        plus.left() + pad + fixture.metrics.px(RUN_ADD_MENU_W) * 0.5,
        plus.bottom() + pad + row_h * 4.5 + fixture.metrics.space(patmos_kit::space::SM),
    );
    assert_eq!(fixture.click(&open, pos), [Intent::PlaceFixed(9)]);
}

#[test]
fn removing_a_fixed_section_answers_from_three_buttons() {
    let fixture = Fixture::new();
    let data = fixed_rows();
    let mut asking = state(&data);
    asking.confirm = Some(Confirm::RemoveFixed {
        id: 1,
        items: 2,
        live: true,
    });
    open_sections(&fixture, &data);
    let _ = fixture.settle(&asking, None);
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0));
    let dialog = Rect::from_center_size(
        screen.center(),
        Vec2::new(patmos_kit::DIALOG_W, patmos_kit::DIALOG_H),
    );
    let here = Pos2::new(
        dialog.right() - patmos_kit::space::MD - patmos_kit::BUTTON_W * 0.5,
        dialog.bottom() - patmos_kit::space::MD - patmos_kit::size::CONTROL * 0.5,
    );
    assert_eq!(fixture.click(&asking, here), [Intent::ConfirmYes]);
    let cancel = Pos2::new(
        here.x - patmos_kit::space::SM - patmos_kit::BUTTON_W,
        here.y,
    );
    assert_eq!(fixture.click(&asking, cancel), [Intent::ConfirmNo]);
    let everywhere = Pos2::new(
        dialog.left() + patmos_kit::space::MD + patmos_kit::BUTTON_W * 0.5,
        here.y,
    );
    assert_eq!(
        fixture.click(&asking, everywhere),
        [Intent::ConfirmItemsToo]
    );
}

#[test]
fn a_chosen_fixed_header_takes_its_items_with_it() {
    assert_eq!(many::whole(&fixed_rows(), &[1]), [1, 2, 3, 4]);
    assert_eq!(many::whole(&fixed_rows(), &[5, 2]), [5, 2]);
    assert_eq!(many::whole(&rows(), &[1]), [1], "an ordinary header alone");
}

/// [Louvor (fixed), A, B, Vídeo, Pregação (empty)]
fn fixed_rows() -> Vec<Row<'static>> {
    let mut rows = rows();
    rows[0].fixed = true;
    rows
}

#[test]
fn a_song_row_menu_edits_the_song_and_hides_the_arrangement() {
    let moves = Moves {
        up: Some(0),
        down: None,
    };
    let menu = Menu::default();
    for moves in [Some(moves), None] {
        let list = entries(Kind::Song, &menu, moves);
        let edit = list
            .iter()
            .find(|entry| entry.action == Some(MenuAction::EditSong))
            .expect("Editar música");
        assert_eq!(edit.text, Text::Id("edit-song"));
        assert!(
            !list.iter().any(|entry| {
                entry.action == Some(MenuAction::EditArrangement)
                    || entry.text == Text::Id("edit-arrangement")
            }),
            "Editar arranjo stays off the menu"
        );
    }
}

#[test]
fn the_right_click_menu_follows_the_row() {
    let options = [(1, "Padrão".to_owned()), (2, "Rodapé".to_owned())];
    let presets = [(5_000, "5 s".to_owned())];
    let song = Menu {
        template_label: Some("Padrão"),
        options: &options,
        assigned: Some(2),
        record: true,
        deck: None,
        own_background: true,
        show_file: false,
        encaixe: None,
        video_end: None,
    };
    let list = entries(Kind::Song, &song, None);
    let actions: Vec<MenuAction> = list.iter().filter_map(|entry| entry.action).collect();
    assert_eq!(
        actions,
        [
            MenuAction::Rename,
            MenuAction::Record,
            MenuAction::EditSong,
            MenuAction::ChooseBackground,
            MenuAction::UseRunBackground,
        ]
    );
    let model = list
        .iter()
        .find(|entry| entry.text == Text::Id("item-model"))
        .expect("text model");
    assert!(model.caret);
    assert_eq!(model.value, Some(Text::Raw("Padrão")));
    let ticked = |action: MenuAction| {
        model
            .children
            .iter()
            .find(|entry| entry.action == Some(action))
            .and_then(|entry| entry.check)
    };
    assert_eq!(ticked(MenuAction::UseRunTemplate), Some(false));
    assert_eq!(ticked(MenuAction::Template(1)), Some(false));
    assert_eq!(ticked(MenuAction::Template(2)), Some(true));

    let deck = Menu {
        deck: Some(DeckMenu {
            interval_ms: Some(7_000),
            looping: true,
            presets: &presets,
        }),
        ..Menu::default()
    };
    let list = entries(Kind::Deck, &deck, None);
    let actions: Vec<MenuAction> = list.iter().filter_map(|entry| entry.action).collect();
    assert_eq!(actions, [MenuAction::DeckLoop, MenuAction::RenameDeck]);
    assert!(
        !actions.contains(&MenuAction::Rename),
        "a deck keeps the one rename it already has"
    );
    let rename = list
        .iter()
        .find(|entry| entry.action == Some(MenuAction::RenameDeck))
        .expect("rename");
    assert!(rename.separator);
    assert_eq!(rename.text, Text::Id("item-rename"));
    let interval = list
        .iter()
        .find(|entry| entry.text == Text::Id("deck-interval-title"))
        .expect("time per image");
    assert!(interval.caret);
    assert_eq!(interval.value, Some(Text::Id("deck-interval-other")));
    let other = interval
        .children
        .iter()
        .find(|entry| entry.action == Some(MenuAction::DeckOther))
        .expect("other");
    assert_eq!(other.check, Some(true), "7 s is not a preset");
    assert_eq!(
        interval
            .children
            .iter()
            .find(|entry| entry.action == Some(MenuAction::DeckInterval(None)))
            .and_then(|entry| entry.check),
        Some(false)
    );
    let fit = list
        .iter()
        .find(|entry| entry.text == Text::Id("deck-fit-run"))
        .expect("encaixe");
    assert!(fit.caret);
    assert_eq!(fit.value, Some(Text::Id("deck-fit-mixed")));
    assert!(fit.children.iter().all(|entry| entry.check == Some(false)));

    // A video offers the file only when it has one. Rename is always first. None at the end
    // reads as back to the background. A section never has this menu.
    let plain = Menu::default();
    let video = entries(Kind::Video, &plain, None);
    assert_eq!(video[0].action, Some(MenuAction::Rename));
    let end = video
        .iter()
        .find(|entry| entry.text == Text::Id("video-end"))
        .expect("end");
    assert_eq!(end.value, Some(Text::Id("video-end-background")));
    assert_eq!(
        end.children
            .iter()
            .find(|entry| entry.action
                == Some(MenuAction::SetVideoEnd(
                    patmos_library::VideoEnd::Background
                )))
            .and_then(|entry| entry.check),
        Some(true)
    );
    assert!(video.iter().any(|entry| entry.text == Text::Id("item-fit")));
    let file = Menu {
        show_file: true,
        ..Menu::default()
    };
    assert!(
        entries(Kind::Video, &file, None)
            .iter()
            .any(|entry| entry.action == Some(MenuAction::ShowFile))
    );
    let own = Menu {
        own_background: true,
        encaixe: Some(patmos_core::Encaixe::Fit),
        ..Menu::default()
    };
    let image = entries(Kind::Image, &own, None);
    let image_actions: Vec<MenuAction> = image.iter().filter_map(|entry| entry.action).collect();
    assert_eq!(
        image_actions,
        [MenuAction::Rename, MenuAction::UseRunBackground]
    );
    let image_fit = image
        .iter()
        .find(|entry| entry.text == Text::Id("item-fit"))
        .expect("encaixe");
    assert_eq!(image_fit.value, Some(Text::Id("encaixe-fit")));
    assert_eq!(
        image_fit
            .children
            .iter()
            .find(|entry| entry.action == Some(MenuAction::SetEncaixe(patmos_core::Encaixe::Fit)))
            .and_then(|entry| entry.check),
        Some(true)
    );
}

// Headless ---------------------------------------------------------------------------------

struct Fixture {
    ctx: egui::Context,
    tr: Tr,
    rect: Rect,
    /// The run order's part of the bottom bar, under the column: the checklist.
    bar: Rect,
    metrics: Metrics,
}

impl Fixture {
    fn new() -> Self {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        Self {
            ctx,
            tr: Tr::new("pt-BR"),
            rect: Rect::from_min_size(Pos2::new(0.0, 36.0), Vec2::new(252.0, 612.0)),
            bar: Rect::from_min_size(Pos2::new(0.0, 648.0), Vec2::new(252.0, 32.0)),
            metrics: Metrics::new(1.0),
        }
    }

    fn frame(&self, state: &State<'_>, events: Vec<Event>) -> Out {
        let mut out = None;
        let mut full = self.ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                events,
                ..Default::default()
            },
            |ui| {
                patmos_kit::arrows::take(ui.ctx());
                out = Some(show(
                    ui,
                    self.rect,
                    self.bar,
                    self.metrics,
                    true,
                    &self.tr,
                    state,
                ));
            },
        );
        full.textures_delta.clear();
        out.expect("the frame ran")
    }

    /// Frames with no input, so memory (focus, hover, expansion) settles.
    fn settle(&self, state: &State<'_>, pos: Option<Pos2>) -> Out {
        let moved = pos
            .map(|pos| vec![Event::PointerMoved(pos)])
            .unwrap_or_default();
        let _ = self.frame(state, moved);
        self.frame(state, Vec::new())
    }

    fn click(&self, state: &State<'_>, pos: Pos2) -> Vec<Intent> {
        let mut intents = self.frame(state, vec![Event::PointerMoved(pos)]).intents;
        intents.extend(self.frame(state, Vec::new()).intents);
        intents.extend(self.frame(state, vec![button(pos, true)]).intents);
        intents.extend(self.frame(state, vec![button(pos, false)]).intents);
        intents.extend(self.frame(state, Vec::new()).intents);
        intents
    }

    fn key(&self, state: &State<'_>, key: Key, modifiers: Modifiers) -> Vec<Intent> {
        let press = |pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        };
        let mut intents = self.frame(state, vec![press(true)]).intents;
        intents.extend(self.frame(state, vec![press(false)]).intents);
        intents
    }
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn row(id: i64, kind: Kind, title: &str) -> Row<'_> {
    Row {
        id,
        kind,
        title,
        live: false,
        selected: false,
        swatch: None,
        menu: Menu::default(),
        air: None,
        special: false,
        fixed: false,
        auto: None,
    }
}

/// [Louvor, A, B, Vídeo, Pregação (empty)]
fn rows() -> Vec<Row<'static>> {
    vec![
        row(1, Kind::Section, "Louvor"),
        row(2, Kind::Song, "Música A"),
        row(3, Kind::Song, "Música B"),
        row(4, Kind::Video, "Vídeo"),
        row(5, Kind::Section, "Pregação"),
    ]
}

/// Opens every section of `rows`, as a test that needs the items in sight must.
fn open_sections(fixture: &Fixture, rows: &[Row<'_>]) {
    let mut full = fixture.ctx.run_ui(egui::RawInput::default(), |ui| {
        for row in rows {
            if row.kind == Kind::Section {
                set_folded(ui, row.id, false);
            }
        }
    });
    full.textures_delta.clear();
}

fn state<'a>(rows: &'a [Row<'a>]) -> State<'a> {
    outer_state(rows)
}

fn outer_state<'a>(rows: &'a [Row<'a>]) -> State<'a> {
    State {
        rows,
        heading: "Culto de domingo",
        date: "Dom, 7 dez",
        count: "3 itens",
        template: Some("Culto de domingo"),
        locked: false,
        can_close: true,
        confirm: None,
        checks: &[],
        name_edit: None,
        ready: Default::default(),
        projection: true,
        pick: &NO_PICK,
        one_open: true,
        missing: &[],
    }
}

/// Opens the event menu with a click on "⋯" and returns its entries.
fn open_menu(fixture: &Fixture, state: &State<'_>) -> Vec<(Intent, Rect)> {
    let bar = fixture.settle(state, None).parts.toolbar;
    let dots = header_parts(bar, fixture.metrics).dots;
    assert_eq!(fixture.click(state, dots.center()), []);
    let out = fixture.settle(state, None);
    assert!(!out.menu.is_empty(), "a click on the dots opens the menu");
    out.menu
}

/// Opens the menu and picks the entry that pushes `intent`.
fn pick(fixture: &Fixture, state: &State<'_>, intent: Intent) -> Vec<Intent> {
    let menu = open_menu(fixture, state);
    let (_, rect) = menu
        .iter()
        .find(|(entry, _)| *entry == intent)
        .unwrap_or_else(|| panic!("{intent:?} is in the menu"));
    let picked = fixture.click(state, rect.center());
    // Whatever was picked, the menu is shut afterwards: close it if a disabled entry kept it.
    egui::Popup::close_id(&fixture.ctx, event_menu_id());
    picked
}

#[test]
fn a_section_name_opens_on_a_double_click() {
    let fixture = Fixture::new();
    let data = rows();
    let out = fixture.settle(&state(&data), None);
    let header = out.placement.rows[0].row;
    let caret = caret_center(header, fixture.metrics);
    let name = Pos2::new(caret.x + 36.0, header.center().y);
    let _ = fixture.click(&state(&data), name);
    assert_eq!(
        focused_selection(&fixture.ctx),
        None,
        "a single click leaves the section name as a label"
    );
    let opened = fixture.settle(&state(&data), None);
    assert!(
        opened.placement.get(1).is_some(),
        "the first click opens the folded section"
    );
    let _ = fixture.click(&state(&data), name);
    assert_eq!(
        focused_selection(&fixture.ctx),
        None,
        "a double click does nothing more than two clicks"
    );
}

#[test]
fn a_new_section_name_is_focused_and_fully_selected_and_a_redraw_leaves_the_older_one() {
    let fixture = Fixture::new();
    let older = "Louvor";
    let created = "Seção 1";
    let data = vec![row(1, Kind::Section, older), row(2, Kind::Section, created)];
    let mut armed = state(&data);
    armed.name_edit = Some(2);
    let _ = fixture.frame(&armed, Vec::new());
    assert_eq!(
        focused_selection(&fixture.ctx),
        Some(0..created.chars().count()),
        "the new section's name is focused and the whole name is selected"
    );

    let _ = fixture.frame(&state(&data), Vec::new());
    assert_eq!(
        focused_selection(&fixture.ctx),
        Some(0..created.chars().count()),
        "a redraw without a new section does not move focus onto the older section"
    );
}

fn focused_selection(ctx: &egui::Context) -> Option<std::ops::Range<usize>> {
    let id = ctx.memory(|memory| memory.focused())?;
    let state = egui::text_edit::TextEditState::load(ctx, id)?;
    let range = state.cursor.char_range()?;
    let sorted = range.as_sorted_char_range();
    Some(usize::from(sorted.start)..usize::from(sorted.end))
}

#[test]
fn rectangles_do_not_move_when_a_row_is_selected_or_goes_live() {
    let fixture = Fixture::new();
    let plain = rows();
    let first = fixture.settle(&state(&plain), None);
    let mut marked = rows();
    marked[1].selected = true;
    let selected = fixture.settle(&state(&marked), None);
    assert_eq!(first.placement, selected.placement);
    assert_eq!(first.parts, selected.parts);
    // With the sections already open, going live moves nothing either.
    // One open at a time folds the others on going live, so it is off here.
    open_sections(&fixture, &marked);
    let before = fixture.settle(
        &State {
            one_open: false,
            missing: &[],
            ..state(&marked)
        },
        None,
    );
    marked[2].live = true;
    let live = fixture.settle(
        &State {
            one_open: false,
            missing: &[],
            ..state(&marked)
        },
        None,
    );
    assert_eq!(before.placement, live.placement);
    assert_eq!(before.parts, live.parts);
}

/// Presses the "⋯" of the placed row at `index` and returns its menu's entries.
fn open_row_menu(fixture: &Fixture, state: &State<'_>, index: usize) -> Vec<(MenuAction, Rect)> {
    let out = fixture.settle(state, None);
    let placed = out.placement.rows[index].row;
    let section = state.rows[index].kind == Kind::Section && !state.rows[index].special;
    let dots = row_parts(placed, section, true, section, fixture.metrics)
        .dots
        .expect("Montar has the \"⋯\"");
    fixture
        .ctx
        .data_mut(|data| data.remove::<Vec<(MenuAction, Rect)>>(row_menu_probe()));
    assert_eq!(fixture.click(state, dots.center()), []);
    let _ = fixture.settle(state, None);
    fixture
        .ctx
        .data(|data| data.get_temp::<Vec<(MenuAction, Rect)>>(row_menu_probe()))
        .expect("the \"⋯\" opens the row's menu")
}

/// Opens the row's menu and presses the first entry with `action`.
fn pick_in_row(
    fixture: &Fixture,
    state: &State<'_>,
    index: usize,
    action: MenuAction,
) -> Vec<Intent> {
    let menu = open_row_menu(fixture, state, index);
    let rect = menu
        .iter()
        .find(|(entry, _)| *entry == action)
        .map(|(_, rect)| *rect)
        .unwrap_or_else(|| panic!("{action:?} is in the menu"));
    fixture.click(state, rect.center())
}

#[test]
fn the_row_menu_moves_and_removes_like_the_old_buttons() {
    let data = rows();
    let open = state(&data);
    let fixture = Fixture::new();
    open_sections(&fixture, &data);
    assert_eq!(
        pick_in_row(&fixture, &open, 1, MenuAction::Remove),
        [Intent::Remove(2)]
    );
    let fixture = Fixture::new();
    open_sections(&fixture, &data);
    assert_eq!(
        pick_in_row(&fixture, &open, 1, MenuAction::MoveTo(2)),
        [Intent::MoveTo { id: 2, to: 2 }]
    );
    let fixture = Fixture::new();
    open_sections(&fixture, &data);
    assert_eq!(
        pick_in_row(&fixture, &open, 1, MenuAction::MoveTo(0)),
        [Intent::MoveTo { id: 2, to: 0 }]
    );
    // A header has the same menu: it moves and goes the same way.
    let fixture = Fixture::new();
    open_sections(&fixture, &data);
    assert_eq!(
        pick_in_row(&fixture, &open, 4, MenuAction::Remove),
        [Intent::Remove(5)]
    );
}

#[test]
fn the_first_row_cannot_go_up() {
    let data = rows();
    let open = state(&data);
    // Its Subir is disabled: a press does nothing.
    assert_eq!(
        pick_in_row(&Fixture::new(), &open, 0, MenuAction::MoveTo(0)),
        []
    );
}

#[test]
fn renomear_opens_the_section_name_and_a_commit_renames_it() {
    let fixture = Fixture::new();
    let data = rows();
    let open = state(&data);
    assert_eq!(
        pick_in_row(&fixture, &open, 0, MenuAction::RenameSection),
        []
    );
    let _ = fixture.settle(&open, None);
    assert_eq!(
        focused_selection(&fixture.ctx),
        Some(0.."Louvor".chars().count()),
        "the whole name is selected"
    );
    let mut typed = fixture
        .frame(&open, vec![Event::Text("Adoração".to_owned())])
        .intents;
    typed.extend(fixture.key(&open, Key::Enter, Modifiers::NONE));
    assert_eq!(
        typed,
        [Intent::RenameSection {
            id: 1,
            name: "Adoração".to_owned()
        }]
    );
}

#[test]
fn esc_takes_back_a_new_section_but_not_an_old_one() {
    for (new, expected) in [(true, vec![Intent::CancelSection(5)]), (false, vec![])] {
        let fixture = Fixture::new();
        let data = rows();
        let open = state(&data);
        open_sections(&fixture, &data);
        if new {
            let made = State {
                name_edit: Some(5),
                ..state(&data)
            };
            let _ = fixture.frame(&made, Vec::new());
        } else {
            let _ = pick_in_row(&fixture, &open, 4, MenuAction::RenameSection);
        }
        let _ = fixture.settle(&open, None);
        assert!(focused_selection(&fixture.ctx).is_some(), "new: {new}");
        let typed = fixture.frame(&open, vec![Event::Text("Meio nome".into())]);
        assert!(typed.intents.is_empty());
        assert_eq!(fixture.key(&open, Key::Escape, Modifiers::NONE), expected);
    }
}

#[test]
fn a_locked_header_without_autoplay_has_no_right_click_menu() {
    let fixture = Fixture::new();
    let data = rows();
    let mut locked = state(&data);
    locked.locked = true;
    let out = fixture.settle(&locked, None);
    let header = out.placement.rows[0].row;
    let right_click = |pos: Pos2, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Secondary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let _ = fixture.frame(&locked, vec![Event::PointerMoved(header.center())]);
    let _ = fixture.frame(&locked, vec![right_click(header.center(), true)]);
    let _ = fixture.frame(&locked, vec![right_click(header.center(), false)]);
    let _ = fixture.settle(&locked, None);
    assert!(!egui::Popup::is_any_open(&fixture.ctx));
}

#[test]
fn a_click_on_an_item_row_selects_it() {
    let fixture = Fixture::new();
    let data = rows();
    open_sections(&fixture, &data);
    let out = fixture.settle(&state(&data), None);
    let target = out.placement.rows[2].row.center() + Vec2::new(10.0, 0.0);
    assert_eq!(
        fixture.click(&state(&data), target),
        [Intent::Select {
            id: 3,
            double: false
        }]
    );
}

#[test]
fn an_add_row_opens_the_ways_to_add_into_its_section() {
    let fixture = Fixture::new();
    let data = rows();
    open_sections(&fixture, &data);
    let out = fixture.settle(&state(&data), None);
    assert!(
        out.placement.loose.is_none(),
        "a section hides the loose row"
    );
    let header = out.placement.rows[4].row;
    let plus = out.placement.rows[4]
        .add
        .expect("the empty Pregação has its add row");
    assert!(plus.top() > header.bottom());
    assert!(
        (plus.left() - header.left() - fixture.metrics.px(RUN_INDENT)).abs() < 0.01,
        "indented like the section's items"
    );
    assert!(!egui::Popup::is_any_open(&fixture.ctx));
    assert!(fixture.click(&state(&data), plus.center()).is_empty());
    assert!(egui::Popup::is_any_open(&fixture.ctx));
    // The menu opens under the plus, left-aligned, with the frame's padding around the rows.
    let pad = fixture.metrics.space(patmos_kit::space::SM);
    // A menu row is 30px at scale 1 (patmos_kit's menu item height).
    let row_h = 30.0;
    for (slot, library) in [Library::Songs, Library::Media, Library::Slides]
        .into_iter()
        .enumerate()
    {
        let pos = Pos2::new(
            plus.left() + pad + fixture.metrics.px(RUN_ADD_MENU_W) * 0.5,
            plus.bottom() + pad + row_h * (slot as f32 + 0.5),
        );
        assert_eq!(
            fixture.click(&state(&data), pos),
            [Intent::Add {
                section: Some(5),
                library
            }]
        );
        // Each pick closes the menu. Open it again for the next choice.
        assert!(fixture.click(&state(&data), plus.center()).is_empty());
    }
    // Seção, last, after a hairline: right after this section and its items.
    let pos = Pos2::new(
        plus.left() + pad + fixture.metrics.px(RUN_ADD_MENU_W) * 0.5,
        plus.bottom() + pad + row_h * 3.5 + fixture.metrics.space(patmos_kit::space::SM),
    );
    assert_eq!(
        fixture.click(&state(&data), pos),
        [Intent::NewSection { after: Some(5) }]
    );
}

#[test]
fn the_add_row_goes_into_its_own_section_or_the_free_list() {
    let pick_song = |state: &State<'_>, add: Rect| {
        let fixture = Fixture::new();
        open_sections(&fixture, state.rows);
        let _ = fixture.settle(state, None);
        assert!(fixture.click(state, add.center()).is_empty());
        let pad = fixture.metrics.space(patmos_kit::space::SM);
        let pos = Pos2::new(
            add.left() + pad + fixture.metrics.px(RUN_ADD_MENU_W) * 0.5,
            add.bottom() + pad + 15.0,
        );
        fixture.click(state, pos)
    };
    let data = rows();
    let open = state(&data);
    let fixture = Fixture::new();
    open_sections(&fixture, &data);
    let out = fixture.settle(&open, None);
    let louvor = out.placement.rows[3]
        .add
        .expect("after the Louvor's last item");
    assert_eq!(
        pick_song(&open, louvor),
        [Intent::Add {
            section: Some(1),
            library: Library::Songs
        }]
    );
    let free_rows = vec![row(1, Kind::Song, "Música A")];
    let mut free = state(&free_rows);
    free.can_close = false;
    let out = Fixture::new().settle(&free, None);
    let loose = out
        .placement
        .loose
        .expect("the free list ends with its add row");
    assert_eq!(
        pick_song(&free, loose),
        [Intent::Add {
            section: None,
            library: Library::Songs
        }]
    );
    let none: Vec<Row<'static>> = Vec::new();
    let empty = state(&none);
    let out = Fixture::new().settle(&empty, None);
    assert!(out.placement.hint.is_some() && out.placement.loose.is_some());
}

#[test]
fn the_announcements_add_row_opens_the_announcements_tab() {
    let fixture = Fixture::new();
    let data = vec![
        Row {
            special: true,
            ..row(1, Kind::Section, "Avisos")
        },
        row(2, Kind::Announcement, "Ceia"),
    ];
    let open = state(&data);
    open_sections(&fixture, &data);
    let out = fixture.settle(&open, None);
    let add = out.placement.rows[1].add.expect("Avisos has its add row");
    assert_eq!(
        fixture.click(&open, add.center()),
        [Intent::OpenAnnouncements]
    );
    assert!(!egui::Popup::is_any_open(&fixture.ctx));
}

#[test]
fn locked_hides_the_controls_and_refuses_the_changes() {
    let fixture = Fixture::new();
    let data = rows();
    let mut locked = state(&data);
    locked.locked = true;
    open_sections(&fixture, &data);
    let out = fixture.settle(&locked, None);
    assert!(out.placement.rows.iter().all(|placed| placed.add.is_none()));
    assert!(out.placement.loose.is_none());
    let a = out.placement.rows[1].row;
    // Where Montar has the "⋯", and a press on the row.
    let parts = row_parts(a, false, true, false, fixture.metrics);
    let changes = |intents: Vec<Intent>| {
        intents
            .into_iter()
            .filter(|intent| matches!(intent, Intent::Remove(_) | Intent::MoveTo { .. }))
            .count()
    };
    assert_eq!(
        changes(fixture.click(&locked, parts.dots.unwrap().center())),
        0
    );
    assert_eq!(changes(fixture.click(&locked, a.center())), 0);
    assert!(!egui::Popup::is_any_open(&fixture.ctx));
    // A drag of the row moves nothing either.
    let from = a.center();
    let to = out.placement.rows[3].row.center();
    let mut dragged = fixture
        .frame(&locked, vec![Event::PointerMoved(from)])
        .intents;
    dragged.extend(fixture.frame(&locked, vec![button(from, true)]).intents);
    for step in 1..=4 {
        let pos = from + (to - from) * (step as f32 / 4.0);
        dragged.extend(
            fixture
                .frame(&locked, vec![Event::PointerMoved(pos)])
                .intents,
        );
    }
    dragged.extend(fixture.frame(&locked, vec![button(to, false)]).intents);
    assert_eq!(changes(dragged), 0);
}

fn intents_of(entries: &[EventEntry]) -> Vec<Intent> {
    entries.iter().map(|entry| entry.intent.clone()).collect()
}

#[test]
fn the_event_menu_lists_the_actions_the_run_order_allows() {
    let data = rows();
    let open = state(&data);
    assert_eq!(
        intents_of(&event_entries(&open)),
        [
            Intent::SaveAsTemplate,
            Intent::OverwriteTemplate,
            Intent::OneOpen,
            Intent::Close,
        ]
    );
    assert!(event_entries(&open).iter().all(|entry| entry.enabled));

    // Locked: the option stays. The lock is the header's button, never an entry.
    let mut locked = state(&data);
    locked.locked = true;
    let entries = event_entries(&locked);
    assert_eq!(
        intents_of(&entries),
        [
            Intent::SaveAsTemplate,
            Intent::OverwriteTemplate,
            Intent::OneOpen,
            Intent::Close,
        ]
    );

    // The free run order cannot close, and with no template there is nothing to overwrite.
    let mut free = state(&data);
    free.can_close = false;
    free.template = None;
    let entries = event_entries(&free);
    assert_eq!(
        intents_of(&entries),
        [
            Intent::SaveAsTemplate,
            Intent::OverwriteTemplate,
            Intent::OneOpen,
        ]
    );
    assert!(!entries[1].enabled, "no template to overwrite");

    // With nothing in it, saving as a template is disabled.
    let none: Vec<Row<'static>> = Vec::new();
    let empty = state(&none);
    let save = event_entries(&empty)
        .into_iter()
        .find(|entry| entry.intent == Intent::SaveAsTemplate)
        .unwrap();
    assert!(!save.enabled);
}

#[test]
fn each_event_menu_entry_pushes_its_intent_and_a_disabled_one_pushes_nothing() {
    let fixture = Fixture::new();
    let data = rows();
    let open = state(&data);
    for intent in [
        Intent::SaveAsTemplate,
        Intent::OverwriteTemplate,
        Intent::OneOpen,
        Intent::Close,
    ] {
        assert_eq!(
            pick(&fixture, &open, intent.clone()),
            std::slice::from_ref(&intent),
            "{intent:?}"
        );
    }
    let mut locked = state(&data);
    locked.locked = true;
    assert_eq!(
        pick(&fixture, &locked, Intent::SaveAsTemplate),
        [Intent::SaveAsTemplate]
    );
    let mut bare = state(&data);
    bare.template = None;
    assert_eq!(pick(&fixture, &bare, Intent::OverwriteTemplate), []);
}

#[test]
fn a_pick_closes_the_event_menu() {
    let fixture = Fixture::new();
    let data = rows();
    let open = state(&data);
    let menu = open_menu(&fixture, &open);
    let first = menu[0].1;
    assert_eq!(
        fixture.click(&open, first.center()),
        [Intent::SaveAsTemplate]
    );
    assert!(fixture.settle(&open, None).menu.is_empty());
}

#[test]
fn a_long_event_name_stops_a_gap_before_the_lock() {
    let fixture = Fixture::new();
    let data = rows();
    let mut long = state(&data);
    long.heading = "Culto de celebração dos cinquenta anos da igreja com batismos e ceia";
    let bar = fixture.settle(&long, None).parts.toolbar;
    let HeaderParts {
        title,
        lock,
        dots,
        minimize,
    } = header_parts(bar, fixture.metrics);
    let gap = fixture.metrics.space(space::LG);
    let before_lock = fixture.metrics.space(space::XXS);
    assert!((title.right() + before_lock - lock.left()).abs() < 0.01);
    assert!((lock.right() - dots.left()).abs() < 0.01);
    assert!((dots.right() - minimize.left()).abs() < 0.01);
    let inset = fixture.metrics.space(space::XS);
    assert!((bar.right() - inset - minimize.right()).abs() < 0.01);
    assert!((title.left() - gap - bar.left()).abs() < 0.01);
    // The name is elided to the title rectangle, so it never reaches the dots.
    let font = fixture.metrics.strong(patmos_kit::TextRole::Title);
    let mut shown = (String::new(), 0.0);
    let _ = fixture.ctx.run_ui(egui::RawInput::default(), |ui| {
        let text = patmos_kit::ellipsize(ui, long.heading, font.clone(), title.width());
        let width = ui
            .painter()
            .layout_no_wrap(text.clone(), font.clone(), egui::Color32::WHITE)
            .size()
            .x;
        shown = (text, width);
    });
    assert!(shown.0.ends_with('…'), "{}", shown.0);
    // paint_text also clips to the title rectangle; the elided name ends short of the lock.
    assert!(
        title.left() + shown.1 < lock.left() - before_lock * 0.5,
        "{} reaches the lock at {}",
        title.left() + shown.1,
        lock.left()
    );
}

#[test]
fn the_lock_in_the_header_toggles_the_lock_in_both_modes() {
    let fixture = Fixture::new();
    let data = rows();
    for locked in [false, true] {
        let mut shown = state(&data);
        shown.locked = locked;
        let bar = fixture.settle(&shown, None).parts.toolbar;
        let lock = header_parts(bar, fixture.metrics).lock;
        assert_eq!(
            fixture.click(&shown, lock.center()),
            [Intent::ToggleLock],
            "locked: {locked}"
        );
    }
}

#[test]
fn a_question_blocks_the_rows_and_answers_by_button_or_escape() {
    let fixture = Fixture::new();
    let data = rows();
    let mut asking = state(&data);
    asking.confirm = Some(Confirm::RemoveLive);
    open_sections(&fixture, &data);
    let out = fixture.settle(&asking, None);
    let target = out.placement.rows[2].row.center();
    assert_eq!(
        fixture.click(&asking, target),
        [Intent::ConfirmNo],
        "a click behind the dialog answers no and reaches no row"
    );
    let no = fixture.key(&asking, Key::Escape, Modifiers::NONE);
    assert!(no.contains(&Intent::ConfirmNo));
    // The dialog is centred in the window; the buttons are at its bottom right.
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0));
    let dialog = Rect::from_center_size(
        screen.center(),
        Vec2::new(patmos_kit::DIALOG_W, patmos_kit::DIALOG_H),
    );
    let yes = Pos2::new(
        dialog.right() - patmos_kit::space::MD - patmos_kit::BUTTON_W * 0.5,
        dialog.bottom() - patmos_kit::space::MD - patmos_kit::size::CONTROL * 0.5,
    );
    assert_eq!(fixture.click(&asking, yes), [Intent::ConfirmYes]);
    let cancel = Pos2::new(yes.x - patmos_kit::space::SM - patmos_kit::BUTTON_W, yes.y);
    assert_eq!(fixture.click(&asking, cancel), [Intent::ConfirmNo]);
}

#[test]
fn everything_works_from_the_keyboard() {
    let fixture = Fixture::new();
    let data = rows();
    open_sections(&fixture, &data);
    let out = fixture.settle(&state(&data), None);
    let target = out.placement.rows[2].row.center() + Vec2::new(10.0, 0.0);
    // A click focuses the row. Ctrl/Cmd+Down and Ctrl/Cmd+Up move it, Delete removes it.
    let _ = fixture.click(&state(&data), target);
    assert_eq!(
        fixture.key(&state(&data), Key::ArrowDown, Modifiers::COMMAND),
        [Intent::MoveTo { id: 3, to: 3 }]
    );
    assert_eq!(
        fixture.key(&state(&data), Key::ArrowUp, Modifiers::COMMAND),
        [Intent::MoveTo { id: 3, to: 1 }]
    );
    assert!(
        fixture
            .key(&state(&data), Key::ArrowDown, Modifiers::ALT)
            .is_empty(),
        "Alt+Down is the live slide, not the row"
    );
    assert_eq!(
        fixture.key(&state(&data), Key::Delete, Modifiers::NONE),
        [Intent::Remove(3)]
    );
    // A locked run order refuses the same keys.
    let mut locked = state(&data);
    locked.locked = true;
    assert!(
        fixture
            .key(&locked, Key::Delete, Modifiers::NONE)
            .is_empty()
    );
    assert!(
        fixture
            .key(&locked, Key::ArrowDown, Modifiers::COMMAND)
            .is_empty()
    );
}

#[test]
fn a_drag_of_the_row_drops_first_inside_a_header_or_between_rows() {
    let fixture = Fixture::new();
    let data = rows();
    open_sections(&fixture, &data);
    let out = fixture.settle(&state(&data), None);
    let b = out.placement.rows[2].row;
    let grip = b.center();
    let drag = |target: Pos2| {
        let st = state(&data);
        let _ = fixture.frame(&st, vec![Event::PointerMoved(grip)]);
        let mut intents = fixture.frame(&st, vec![button(grip, true)]).intents;
        for step in [grip + Vec2::new(0.0, 8.0), target] {
            intents.extend(fixture.frame(&st, vec![Event::PointerMoved(step)]).intents);
        }
        intents.extend(fixture.frame(&st, Vec::new()).intents);
        intents.extend(fixture.frame(&st, vec![button(target, false)]).intents);
        intents.extend(fixture.frame(&st, Vec::new()).intents);
        intents
    };
    // On the "Pregação" header (the last, empty section): first inside it.
    let header = out.placement.rows[4].row.center();
    assert_eq!(drag(header), [Intent::MoveTo { id: 3, to: 4 }]);
    // On the lower half of the video row: right after it.
    let video = out.placement.rows[3].row;
    assert_eq!(
        drag(Pos2::new(video.center().x, video.bottom() - 2.0)),
        [Intent::MoveTo { id: 3, to: 3 }]
    );
    // On the header of "Louvor": first inside it.
    let louvor = out.placement.rows[0].row.center();
    assert_eq!(drag(louvor), [Intent::MoveTo { id: 3, to: 1 }]);
}

/// [Louvor, Música A, Palavra, Música C]
fn two_sections() -> Vec<Row<'static>> {
    vec![
        row(1, Kind::Section, "Louvor"),
        row(2, Kind::Song, "Música A"),
        row(3, Kind::Section, "Palavra"),
        row(4, Kind::Song, "Música C"),
    ]
}

fn caret_center(header: Rect, metrics: Metrics) -> Pos2 {
    let left = header.left() + metrics.space(patmos_kit::space::SM);
    let side = metrics
        .px(patmos_kit::size::CONTROL_SM)
        .min(header.height());
    Pos2::new(left + side * 0.5, header.center().y)
}

#[test]
fn a_caret_click_folds_that_section_and_the_fold_survives_the_next_frame() {
    let fixture = Fixture::new();
    let data = two_sections();
    // The caret alone: opening one section leaves the others, as with the option off.
    fn state<'a>(rows: &'a [Row<'a>]) -> State<'a> {
        State {
            one_open: false,
            missing: &[],
            ..outer_state(rows)
        }
    }
    open_sections(&fixture, &data);
    let open = fixture.settle(&state(&data), None);
    let header = open.placement.rows[0].row;
    let away = Pos2::new(1.0, 1.0);
    assert!(
        fixture
            .click(&state(&data), caret_center(header, fixture.metrics))
            .is_empty(),
        "folding is view state, not an intent"
    );
    let folded = fixture.settle(&state(&data), Some(away));
    let shown: Vec<usize> = folded.placement.rows.iter().map(|row| row.index).collect();
    assert_eq!(shown, [0, 2, 3], "Louvor's item hides; Palavra's stays");
    assert_eq!(folded.placement.rows[0].row, header);
    assert_eq!(folded.parts, open.parts);
    // The fold is the section's, so it follows the id when the rows are reordered.
    let moved = [
        row(3, Kind::Section, "Palavra"),
        row(4, Kind::Song, "Música C"),
        row(1, Kind::Section, "Louvor"),
        row(2, Kind::Song, "Música A"),
    ];
    let followed = fixture.settle(&state(&moved), Some(away));
    let shown: Vec<usize> = followed
        .placement
        .rows
        .iter()
        .map(|row| row.index)
        .collect();
    assert_eq!(shown, [0, 1, 2]);
    // A second click on the same section opens it again.
    let louvor = followed.placement.get(2).expect("Louvor's header").row;
    assert!(
        fixture
            .click(&state(&moved), caret_center(louvor, fixture.metrics))
            .is_empty()
    );
    let again = fixture.settle(&state(&moved), Some(away));
    let shown: Vec<usize> = again.placement.rows.iter().map(|row| row.index).collect();
    assert_eq!(shown, [0, 1, 2, 3]);
}

#[test]
fn a_drop_on_a_folded_header_still_lands_first_inside_it() {
    let fixture = Fixture::new();
    let data = two_sections();
    open_sections(&fixture, &data);
    let open = fixture.settle(&state(&data), None);
    let header = open.placement.rows[0].row;
    let _ = fixture.click(&state(&data), caret_center(header, fixture.metrics));
    let folded = fixture.settle(&state(&data), None);
    assert_eq!(folded.placement.rows[0].row, header);
    let song = folded.placement.rows[2].row;
    let grip = song.center();
    let target = header.center();
    let st = state(&data);
    let _ = fixture.frame(&st, vec![Event::PointerMoved(grip)]);
    let mut intents = fixture.frame(&st, vec![button(grip, true)]).intents;
    for step in [grip + Vec2::new(0.0, 8.0), target] {
        intents.extend(fixture.frame(&st, vec![Event::PointerMoved(step)]).intents);
    }
    intents.extend(fixture.frame(&st, Vec::new()).intents);
    intents.extend(fixture.frame(&st, vec![button(target, false)]).intents);
    intents.extend(fixture.frame(&st, Vec::new()).intents);
    assert_eq!(intents, [Intent::MoveTo { id: 4, to: 1 }]);
}

#[test]
fn a_locked_run_order_does_not_drag() {
    let fixture = Fixture::new();
    let data = rows();
    let mut locked = state(&data);
    locked.locked = true;
    open_sections(&fixture, &data);
    let out = fixture.settle(&locked, None);
    let b = out.placement.rows[2].row;
    let grip = b.center();
    let target = out.placement.rows[4].row.center();
    let mut intents = fixture
        .frame(&locked, vec![Event::PointerMoved(grip)])
        .intents;
    intents.extend(fixture.frame(&locked, vec![button(grip, true)]).intents);
    intents.extend(
        fixture
            .frame(&locked, vec![Event::PointerMoved(target)])
            .intents,
    );
    intents.extend(fixture.frame(&locked, vec![button(target, false)]).intents);
    assert!(
        intents
            .iter()
            .all(|intent| !matches!(intent, Intent::MoveTo { .. })),
        "{intents:?}"
    );
}

#[test]
fn the_column_fits_at_the_smallest_scale() {
    let mut fixture = Fixture::new();
    fixture.metrics = Metrics::new(0.75);
    fixture.rect = Rect::from_min_size(Pos2::new(0.0, 36.0), Vec2::new(189.0, 474.0));
    let data = rows();
    let out = fixture.settle(&state(&data), None);
    for placed in &out.placement.rows {
        assert!(fixture.rect.contains_rect(placed.row));
    }
}

#[test]
fn a_click_anywhere_on_an_announcement_row_only_selects_it() {
    let fixture = Fixture::new();
    let mut data = rows();
    data.push(row(6, Kind::Announcement, "Carro com farol aceso"));
    open_sections(&fixture, &data);
    for air in [None, Some(77)] {
        data[5].air = air;
        let mut locked = state(&data);
        locked.locked = true;
        // Going on air must not fold the other sections under the pointer.
        locked.one_open = false;
        let out = fixture.settle(&locked, None);
        let placed = out.placement.rows[5].row;
        // Where the row's "Publicar" was, and on its title: the row is selected, nothing more.
        for pos in [
            Pos2::new(placed.right() - 20.0, placed.center().y),
            Pos2::new(placed.left() + 60.0, placed.center().y),
        ] {
            assert_eq!(
                fixture.click(&locked, pos),
                [Intent::Select {
                    id: 6,
                    double: false
                }],
                "on air: {air:?}"
            );
        }
    }
}

fn with_auto(mut rows: Vec<Row<'static>>, running: bool) -> Vec<Row<'static>> {
    for row in &mut rows {
        if row.kind == Kind::Section {
            row.auto = Some(AutoMenu {
                secs: 10,
                looping: false,
                transition: AutoTransition::Fade,
                running,
                steps: 3,
            });
        }
    }
    rows
}

/// The autoplay menu of the section with `id` is open.
fn auto_open(fixture: &Fixture, id: i64) -> bool {
    let list = fixture
        .ctx
        .data(|data| data.get_temp::<Id>(auto_menu_probe(id)));
    list.is_some_and(|popup| egui::Popup::is_id_open(&fixture.ctx, popup))
}

#[test]
fn autoplay_opens_from_the_dots_while_locked_and_open() {
    let data = with_auto(rows(), false);
    for locked in [false, true] {
        let fixture = Fixture::new();
        let shown = State {
            locked,
            ..state(&data)
        };
        assert!(!auto_open(&fixture, 1));
        // Opening a menu is not an intent of the column, and nothing is selected by it.
        assert_eq!(pick_in_row(&fixture, &shown, 0, MenuAction::Autoplay), []);
        assert!(auto_open(&fixture, 1), "locked: {locked}");
    }
}

#[test]
fn a_right_click_on_a_header_offers_the_autoplay_too() {
    let data = with_auto(rows(), false);
    for locked in [false, true] {
        let fixture = Fixture::new();
        let shown = State {
            locked,
            ..state(&data)
        };
        let header = fixture.settle(&shown, None).placement.rows[0].row;
        let pos = Pos2::new(header.center().x, header.center().y);
        let press = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let _ = fixture.frame(&shown, vec![Event::PointerMoved(pos)]);
        let _ = fixture.frame(&shown, vec![press(true)]);
        let _ = fixture.frame(&shown, vec![press(false)]);
        let _ = fixture.settle(&shown, None);
        let menu = fixture
            .ctx
            .data(|data| data.get_temp::<Vec<(MenuAction, Rect)>>(row_menu_probe()))
            .expect("a menu");
        let (_, rect) = menu
            .iter()
            .find(|(action, _)| *action == MenuAction::Autoplay)
            .expect("the autoplay entry");
        assert_eq!(fixture.click(&shown, rect.center()), []);
        assert!(auto_open(&fixture, 1), "locked: {locked}");
    }
}

#[test]
fn while_locked_only_the_autoplay_of_a_section_acts() {
    let locked = section_entries(true, false, None);
    let open = section_entries(
        true,
        false,
        Some(Moves {
            up: Some(0),
            down: Some(2),
        }),
    );
    assert_eq!(locked.len(), open.len(), "the same menu in both modes");
    for entry in &locked {
        assert_eq!(entry.enabled, entry.action == Some(MenuAction::Autoplay));
    }
    assert!(open.iter().all(|entry| entry.enabled));
    assert!(
        !section_entries(
            false,
            false,
            Some(Moves {
                up: None,
                down: None
            })
        )
        .iter()
        .any(|entry| entry.action == Some(MenuAction::Autoplay)),
        "the announcements have no autoplay"
    );
}

#[test]
fn a_running_autoplay_moves_nothing_on_the_header() {
    let fixture = Fixture::new();
    let idle = with_auto(rows(), false);
    let running = with_auto(rows(), true);
    let first = fixture.settle(&state(&idle), None);
    let second = fixture.settle(&state(&running), None);
    assert_eq!(first.placement, second.placement);
}

fn laid(rows: &[Row<'_>], folded: &[bool]) -> (Placement, Rect) {
    let metrics = Metrics::new(1.0);
    let sections: Vec<bool> = rows.iter().map(|row| row.kind == Kind::Section).collect();
    let shapes = shapes(&sections, false, folded);
    let origin = Pos2::new(10.0, 20.0);
    let placed = place(
        &shapes,
        loose_visible(&sections, false),
        origin,
        200.0,
        metrics,
    );
    let list = Rect::from_min_size(origin, Vec2::new(200.0, 400.0));
    (placed, list)
}

#[test]
fn each_section_is_a_file_target_down_to_the_next_header() {
    let rows = rows();
    let (placed, list) = laid(&rows, &[]);
    let (regions, blocked) = file_regions(&rows, &placed, list);
    assert!(blocked.is_empty());
    let video = placed.get(3).expect("vídeo").row.center();
    let pregacao = placed.get(4).expect("pregação").row;
    assert_eq!(
        file_spot_at(&regions, &blocked, video),
        Some(FileSpot::Section(1))
    );
    assert_eq!(regions[0].rect.bottom(), pregacao.top());
    assert_eq!(
        file_spot_at(&regions, &blocked, pregacao.center()),
        Some(FileSpot::Section(5))
    );
    // Its add row belongs to it.
    let add = placed
        .get(4)
        .and_then(|placed| placed.add)
        .expect("add row");
    assert_eq!(regions[1].rect.bottom(), add.bottom());
}

#[test]
fn a_folded_section_keeps_the_gap_where_its_items_were() {
    let rows = rows();
    let (placed, list) = laid(&rows, &[true]);
    assert!(placed.get(1).is_none(), "a folded section hides its items");
    let (regions, blocked) = file_regions(&rows, &placed, list);
    let header = placed.get(0).expect("header").row;
    let next = placed.get(4).expect("pregação").row;
    assert_eq!(regions[0].rect.top(), header.top());
    assert_eq!(regions[0].rect.bottom(), next.top());
    assert_eq!(
        file_spot_at(&regions, &blocked, header.center()),
        Some(FileSpot::Section(1))
    );
}

#[test]
fn the_list_is_the_root_when_it_has_no_ordinary_section_and_anuncios_is_a_hole() {
    let (placed, list) = laid(&[], &[]);
    let (regions, blocked) = file_regions(&[], &placed, list);
    assert!(blocked.is_empty());
    assert_eq!(
        file_spot_at(&regions, &blocked, list.center()),
        Some(FileSpot::Root)
    );

    let mut only = vec![row(9, Kind::Section, "Anúncios")];
    only[0].special = true;
    let (placed, list) = laid(&only, &[]);
    let (regions, blocked) = file_regions(&only, &placed, list);
    let header = placed.get(0).expect("anúncios").row;
    assert_eq!(file_spot_at(&regions, &blocked, header.center()), None);
    // Its add row is part of the hole; below it is the root.
    let add = placed
        .get(0)
        .and_then(|placed| placed.add)
        .expect("add row");
    assert_eq!(file_spot_at(&regions, &blocked, add.center()), None);
    let below = Pos2::new(header.center().x, add.bottom() + 8.0);
    assert_eq!(
        file_spot_at(&regions, &blocked, below),
        Some(FileSpot::Root)
    );
}

/// One frame with the pointer at `pos`, optionally hovering and dropping files.
fn drop_frame(
    fixture: &Fixture,
    state: &State<'_>,
    enabled: bool,
    pos: Pos2,
    hover: bool,
    files: &[&str],
) -> Vec<Intent> {
    let mut intents = Vec::new();
    let mut raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
        events: vec![Event::PointerMoved(pos)],
        dropped_files: files
            .iter()
            .map(|name| super::super::test_dropped_file(*name))
            .collect(),
        ..Default::default()
    };
    if hover {
        raw.hovered_files = vec![egui::HoveredFile::default()];
    }
    let mut full = fixture.ctx.run_ui(raw, |ui| {
        intents = show(
            ui,
            fixture.rect,
            fixture.bar,
            fixture.metrics,
            enabled,
            &fixture.tr,
            state,
        )
        .intents;
    });
    full.textures_delta.clear();
    intents
}

#[test]
fn files_dropped_on_the_column_are_reported_in_order() {
    let fixture = Fixture::new();
    let data = rows();
    let laid = fixture.settle(&state(&data), None);
    let louvor = laid.placement.rows[0].row.center();
    let pregacao = laid
        .placement
        .rows
        .iter()
        .find(|placed| placed.index == 4)
        .expect("pregação")
        .row
        .center();
    let intents = drop_frame(
        &fixture,
        &state(&data),
        true,
        louvor,
        false,
        &["/a/um.png", "/a/dois.mp4"],
    );
    assert_eq!(
        intents,
        [Intent::DropFiles {
            paths: vec!["/a/um.png".into(), "/a/dois.mp4".into()],
            into: FileSpot::Section(1),
        }]
    );
    let intents = drop_frame(
        &fixture,
        &state(&data),
        true,
        pregacao,
        false,
        &["/a/tres.png"],
    );
    assert_eq!(
        intents,
        [Intent::DropFiles {
            paths: vec!["/a/tres.png".into()],
            into: FileSpot::Section(5),
        }]
    );
    assert!(
        drop_frame(
            &fixture,
            &state(&data),
            true,
            Pos2::new(100.0, 48.0 + RUN_TOOLBAR_H / 2.0),
            false,
            &["/a/um.png"]
        )
        .iter()
        .all(|intent| !matches!(intent, Intent::DropFiles { .. }))
    );
}

#[test]
fn a_drop_outside_the_column_is_left_in_the_input() {
    let fixture = Fixture::new();
    let data = rows();
    let outside = Pos2::new(900.0, 300.0);
    assert!(drop_frame(&fixture, &state(&data), true, outside, true, &[]).is_empty());
    assert!(
        drop_frame(
            &fixture,
            &state(&data),
            true,
            outside,
            false,
            &["/a/um.png"]
        )
        .is_empty()
    );
}

#[test]
fn a_locked_column_and_a_busy_centre_refuse_the_drop() {
    let fixture = Fixture::new();
    let data = rows();
    let inside = fixture.rect.center();
    let mut locked = state(&data);
    locked.locked = true;
    let intents = drop_frame(&fixture, &locked, true, inside, false, &["/a/um.png"]);
    assert_eq!(intents, [Intent::DropRefused(DropRefusal::Locked)]);
    let intents = drop_frame(
        &fixture,
        &state(&data),
        false,
        inside,
        false,
        &["/a/um.png"],
    );
    assert_eq!(intents, [Intent::DropRefused(DropRefusal::Busy)]);
}

// Checklist ----------------------------------------------------------------------------------

fn checks<'a>(items: &'a [(&'a str, bool)]) -> Vec<Check<'a>> {
    items
        .iter()
        .map(|(label, done)| Check { label, done: *done })
        .collect()
}

fn with_checks<'a>(rows: &'a [Row<'a>], list: &'a [Check<'a>]) -> State<'a> {
    State {
        checks: list,
        ..state(rows)
    }
}

/// Where the bar sits, and a point on it, in the fixture's column.
fn bar_point(fixture: &Fixture) -> Pos2 {
    fixture.bar.center()
}

#[test]
fn the_bar_is_neutral_until_everything_is_done() {
    let none = checks(&[("A", false), ("B", false)]);
    let some = checks(&[("A", true), ("B", false)]);
    let all = checks(&[("A", true), ("B", true)]);
    assert_eq!(checklist::tone(&[]), checklist::Tone::Empty);
    assert_eq!(checklist::tone(&none), checklist::Tone::None);
    assert_eq!(checklist::tone(&some), checklist::Tone::Some);
    assert_eq!(checklist::tone(&all), checklist::Tone::All);
    let theme = patmos_kit::Theme::patmos();
    for tone in [
        checklist::Tone::Empty,
        checklist::Tone::None,
        checklist::Tone::Some,
    ] {
        assert_eq!(checklist::fill(&theme, tone), theme.text.soft, "{tone:?}");
    }
    assert_eq!(
        checklist::fill(&theme, checklist::Tone::All),
        theme.status.good
    );
    assert_eq!(checklist::done(&some), 1);
}

#[test]
fn the_bar_fills_as_far_as_it_is_done_and_turns_green_when_all_is() {
    let fixture = Fixture::new();
    let data = rows();
    let probe = |list: &[Check<'_>]| {
        let mut shapes = Vec::new();
        let state = with_checks(&data, list);
        let mut full = fixture.ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                ..Default::default()
            },
            |ui| {
                let _ = show(
                    ui,
                    fixture.rect,
                    fixture.bar,
                    fixture.metrics,
                    true,
                    &fixture.tr,
                    &state,
                );
            },
        );
        full.textures_delta.clear();
        let footer = fixture.bar;
        for clipped in &full.shapes {
            if let egui::Shape::Rect(rect) = &clipped.shape
                && footer.contains_rect(rect.rect)
                && rect.rect.width() > 0.0
                && rect.rect.height() > 0.0
            {
                shapes.push(rect.fill);
            }
        }
        shapes
    };
    let theme = patmos_kit::Theme::patmos();
    let some = checks(&[("A", true), ("B", false)]);
    let all = checks(&[("A", true)]);
    let none = checks(&[("A", false)]);
    // No red, no amber: a quiet track, filled soft as far as it is done.
    for list in [&none[..], &some[..], &[][..]] {
        let fills = probe(list);
        assert!(fills.contains(&theme.surface.control));
        assert!(!fills.contains(&theme.status.bad));
        assert!(!fills.contains(&theme.status.partial));
        assert!(!fills.contains(&theme.status.good));
    }
    assert!(probe(&some).contains(&theme.text.soft));
    assert!(
        !probe(&none).contains(&theme.text.soft),
        "nothing done, nothing filled"
    );
    assert!(probe(&all).contains(&theme.status.good));
}

#[test]
fn the_open_list_ticks_by_box_or_text_and_removes_by_the_x() {
    let fixture = Fixture::new();
    let data = rows();
    let list = checks(&[("Ligar o projetor", false), ("Testar o som", true)]);
    let state = with_checks(&data, &list);
    // Closed: nothing but the bar answers.
    assert_eq!(fixture.click(&state, bar_point(&fixture)), []);
    let _ = fixture.settle(&state, None);
    // Open: the first item sits just above the bar, the last one right over it.
    let footer = fixture.bar;
    let item_h = fixture.metrics.px(CHECK_ITEM_H);
    let field_top = footer.top() - fixture.metrics.px(patmos_kit::space::MD) * 0.75 - item_h;
    let second = field_top - item_h - 3.0;
    let first = second - item_h - 3.0;
    let box_x = fixture.rect.left() + fixture.metrics.px(patmos_kit::space::MD) * 0.75 + 4.0;
    let text_x = box_x + 60.0;
    let x_x = footer.right() - fixture.metrics.px(patmos_kit::space::MD) * 0.75 - 4.0;
    let at = |x: f32, top: f32| Pos2::new(x, top + item_h * 0.5);
    assert_eq!(
        fixture.click(&state, at(box_x, first)),
        [Intent::CheckToggle(0)]
    );
    assert_eq!(
        fixture.click(&state, at(text_x, second)),
        [Intent::CheckToggle(1)]
    );
    assert_eq!(
        fixture.click(&state, at(x_x, first)),
        [Intent::CheckRemove(0)]
    );
}

#[test]
fn enter_in_the_field_adds_an_item_and_a_blank_one_adds_nothing() {
    let fixture = Fixture::new();
    let data = rows();
    let list = checks(&[("A", false)]);
    let state = with_checks(&data, &list);
    let _ = fixture.click(&state, bar_point(&fixture));
    let _ = fixture.settle(&state, None);
    let footer = fixture.bar;
    let item_h = fixture.metrics.px(CHECK_ITEM_H);
    let field = Pos2::new(
        footer.center().x,
        footer.top() - fixture.metrics.px(patmos_kit::space::MD) * 0.75 - item_h * 0.5,
    );
    let _ = fixture.click(&state, field);
    // Enter on an empty field does nothing.
    assert_eq!(fixture.key(&state, Key::Enter, Modifiers::NONE), []);
    let typed = fixture.frame(&state, vec![Event::Text("Chave do salão".into())]);
    assert!(typed.intents.is_empty());
    let mut intents = fixture.key(&state, Key::Enter, Modifiers::NONE);
    intents.extend(fixture.frame(&state, Vec::new()).intents);
    assert_eq!(intents, [Intent::CheckAdd("Chave do salão".into())]);
}

#[test]
fn a_locked_run_order_shows_no_checklist() {
    let fixture = Fixture::new();
    let data = rows();
    let list = checks(&[("A", false)]);
    let locked = State {
        locked: true,
        ..with_checks(&data, &list)
    };
    // Locked, the bottom bar has no checklist: a press there opens nothing.
    let intents = fixture.click(&locked, bar_point(&fixture));
    let _ = fixture.settle(&locked, None);
    assert!(
        !intents
            .iter()
            .any(|intent| matches!(intent, Intent::CheckToggle(_) | Intent::CheckAdd(_))),
        "{intents:?}"
    );
    let footer = fixture.bar;
    let item_h = fixture.metrics.px(CHECK_ITEM_H);
    let above = Pos2::new(fixture.rect.left() + 8.0, footer.top() - item_h * 1.5);
    assert!(
        !fixture
            .click(&locked, above)
            .contains(&Intent::CheckToggle(0))
    );
}

#[test]
fn the_open_list_shows_every_item_without_scrolling_while_the_window_has_room() {
    let labels: Vec<String> = (0..60).map(|index| format!("Item {index}")).collect();
    let data = rows();
    for (count, scrolls) in [(1, false), (8, false), (16, false), (60, true)] {
        let fixture = Fixture::new();
        let list: Vec<Check<'_>> = labels[..count]
            .iter()
            .map(|label| Check { label, done: false })
            .collect();
        let state = with_checks(&data, &list);
        let _ = fixture.click(&state, bar_point(&fixture));
        let _ = fixture.settle(&state, None);
        patmos_kit::scroll_probe_reset(&fixture.ctx);
        let _ = fixture.frame(&state, Vec::new());
        let over = patmos_kit::scroll_overflow(&fixture.ctx);
        assert_eq!(over > 0.5, scrolls, "{count} items: {over} too tall");
        // The field is in view, right above the bar, whatever the list.
        let field = Pos2::new(
            fixture.bar.center().x,
            fixture.bar.top()
                - fixture.metrics.space(patmos_kit::space::SM)
                - fixture.metrics.px(CHECK_ITEM_H) * 0.5,
        );
        let _ = fixture.click(&state, field);
        let _ = fixture.frame(&state, vec![Event::Text("Chave".into())]);
        let mut intents = fixture.key(&state, Key::Enter, Modifiers::NONE);
        intents.extend(fixture.frame(&state, Vec::new()).intents);
        assert_eq!(intents, [Intent::CheckAdd("Chave".into())], "{count} items");
    }
}

#[test]
fn the_open_list_does_not_move_the_rows() {
    let fixture = Fixture::new();
    let data = rows();
    let list = checks(&[("A", false), ("B", true), ("C", false)]);
    let state = with_checks(&data, &list);
    let closed = fixture.settle(&state, None);
    let _ = fixture.click(&state, bar_point(&fixture));
    let open = fixture.settle(&state, None);
    assert_eq!(closed.placement, open.placement);
    assert_eq!(closed.parts, open.parts);
    // And the rows end above the bar, so the bar never covers one.
    let last = open.placement.rows.last().unwrap().row;
    assert!(last.bottom() <= fixture.bar.top() + 0.5);
}

#[test]
fn a_section_holds_the_live_item_only_when_it_sits_under_it() {
    let mut data = rows();
    data.push(row(6, Kind::Song, "Música C"));
    assert!(!holds_live(&data, 0), "nothing is live");
    assert!(!holds_live(&data, 4), "nothing is live");

    data[2].live = true;
    assert!(holds_live(&data, 0), "the live song is under Louvor");
    assert!(
        !holds_live(&data, 4),
        "the live song is under another section"
    );
    assert!(!holds_live(&data, 2), "an item is not a section");

    data[2].live = false;
    data[5].live = true;
    assert!(holds_live(&data, 4), "the live song is under Pregação");
    assert!(
        !holds_live(&data, 0),
        "the live song is under another section"
    );
}

#[test]
fn an_announcement_on_air_counts_as_live_under_its_section() {
    let data = vec![
        row(1, Kind::Section, "Avisos"),
        Row {
            air: Some(7),
            ..row(2, Kind::Announcement, "Ceia")
        },
    ];
    assert!(holds_live(&data, 0));
}

#[test]
fn the_event_menu_opens_under_a_header_for_the_date_and_count() {
    let fixture = Fixture::new();
    let data = rows();
    let open = state(&data);
    let bar = fixture.settle(&open, None).parts.toolbar;
    let dots = header_parts(bar, fixture.metrics).dots;
    let entries = open_menu(&fixture, &open);
    let first = entries.first().expect("the menu has entries").1;
    assert!(
        first.top() >= dots.bottom() + fixture.metrics.px(patmos_kit::MENU_HEADER_H),
        "the first entry at {} leaves no room for the header under {}",
        first.top(),
        dots.bottom()
    );
}

#[test]
fn a_section_header_is_dragged_by_its_row_and_a_press_still_selects_an_item() {
    let fixture = Fixture::new();
    let data = two_sections();
    open_sections(&fixture, &data);
    let st = state(&data);
    let out = fixture.settle(&st, None);
    // "Palavra" by the empty space right of its name, onto the top of "Louvor".
    let palavra = out.placement.rows[2].row;
    let from = Pos2::new(
        palavra.center().x + palavra.width() * 0.25,
        palavra.center().y,
    );
    let target = Pos2::new(from.x, out.placement.rows[0].row.top() + 2.0);
    let _ = fixture.frame(&st, vec![Event::PointerMoved(from)]);
    let mut intents = fixture.frame(&st, vec![button(from, true)]).intents;
    for step in [from + Vec2::new(0.0, -8.0), target] {
        intents.extend(fixture.frame(&st, vec![Event::PointerMoved(step)]).intents);
    }
    intents.extend(fixture.frame(&st, Vec::new()).intents);
    intents.extend(fixture.frame(&st, vec![button(target, false)]).intents);
    intents.extend(fixture.frame(&st, Vec::new()).intents);
    assert!(
        intents
            .iter()
            .any(|intent| matches!(intent, Intent::MoveTo { id: 3, .. })),
        "{intents:?}"
    );
    // A press without a move on an item is still a click that selects it.
    let song = fixture
        .settle(&st, Some(Pos2::new(1.0, 1.0)))
        .placement
        .rows[1]
        .row;
    let clicked = fixture.click(&st, song.center());
    assert!(
        clicked
            .iter()
            .any(|intent| matches!(intent, Intent::Select { id: 2, .. })),
        "{clicked:?}"
    );
}

#[test]
fn a_live_row_keeps_its_outline_and_drops_the_amber_tile_when_the_church_cannot_see() {
    let fixture = Fixture::new();
    let mut data = rows();
    data[1].live = true;
    open_sections(&fixture, &data);
    let shown = state(&data);
    let mut hidden = state(&data);
    hidden.projection = false;
    let shown_out = fixture.settle(&shown, None);
    let hidden_out = fixture.settle(&hidden, None);
    let shown_row = shown_out.placement.get(1).expect("song").row;
    let hidden_row = hidden_out.placement.get(1).expect("song").row;
    assert_eq!(shown_row, hidden_row, "the live row moved");

    let fills = |state: &State<'_>| {
        let mut full = fixture.ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                ..Default::default()
            },
            |ui| {
                let _ = show(
                    ui,
                    fixture.rect,
                    fixture.bar,
                    fixture.metrics,
                    true,
                    &fixture.tr,
                    state,
                );
            },
        );
        full.textures_delta.clear();
        let mut found = Vec::new();
        for clipped in &full.shapes {
            if let egui::Shape::Rect(rect) = &clipped.shape
                && shown_row.intersects(rect.rect)
                && rect.fill != egui::Color32::TRANSPARENT
            {
                found.push(rect.fill);
            }
        }
        found
    };
    let theme = patmos_kit::Theme::patmos();
    assert!(fills(&shown).contains(&theme.emphasis));
    assert!(
        !fills(&hidden).contains(&theme.emphasis),
        "hidden still paints an amber tile"
    );
}

// Several rows -----------------------------------------------------------------------------

fn chosen(ids: &[i64]) -> Pick<i64> {
    Pick {
        ids: ids.to_vec(),
        anchor: ids.last().copied(),
    }
}

impl Fixture {
    /// A click at `pos` with these keys held.
    fn click_with(&self, state: &State<'_>, pos: Pos2, modifiers: Modifiers) -> Vec<Intent> {
        let held = |held| vec![Event::ModifiersChanged(held)];
        let mut intents = self.frame(state, held(modifiers)).intents;
        intents.extend(self.click(state, pos));
        intents.extend(self.frame(state, held(Modifiers::NONE)).intents);
        intents
    }
}

#[test]
fn ctrl_and_shift_choose_rows_and_open_nothing() {
    let fixture = Fixture::new();
    let mut data = rows();
    data[1].selected = true;
    open_sections(&fixture, &data);
    let at = |index: usize, out: &Out| out.placement.rows[index].row.center();
    let out = fixture.settle(&state(&data), None);
    // Nothing chosen yet: it starts from the open item.
    assert_eq!(
        fixture.click_with(&state(&data), at(3, &out), Modifiers::COMMAND),
        [Intent::Choose(chosen(&[2, 4]))]
    );
    assert_eq!(
        fixture.click_with(&state(&data), at(3, &out), Modifiers::SHIFT),
        [Intent::Choose(Pick {
            ids: vec![2, 3, 4],
            anchor: Some(2),
        })]
    );
    // A header is a row too, by its name.
    let several = chosen(&[2, 3]);
    let mut st = state(&data);
    st.pick = &several;
    assert_eq!(
        fixture.click_with(&st, at(4, &out), Modifiers::COMMAND),
        [Intent::Choose(Pick {
            ids: vec![2, 3, 5],
            anchor: Some(5),
        })]
    );
    // A locked run order chooses nothing, and still opens nothing.
    st.locked = true;
    let out = fixture.settle(&st, None);
    let row = out.placement.rows[2].row.center();
    assert_eq!(fixture.click_with(&st, row, Modifiers::COMMAND), []);
}

#[test]
fn the_keys_act_on_every_chosen_row() {
    let fixture = Fixture::new();
    let data = rows();
    open_sections(&fixture, &data);
    let out = fixture.settle(&state(&data), None);
    let _ = fixture.click(&state(&data), out.placement.rows[2].row.center());
    let all = fixture.key(&state(&data), Key::A, Modifiers::COMMAND);
    let [Intent::Choose(pick)] = &all[..] else {
        panic!("Ctrl+A: {all:?}");
    };
    assert_eq!(pick.ids, [1, 2, 3, 4, 5]);

    let several = chosen(&[2, 3]);
    let mut st = state(&data);
    st.pick = &several;
    assert_eq!(
        fixture.key(&st, Key::ArrowDown, Modifiers::COMMAND),
        [Intent::Order(vec![1, 4, 2, 3, 5])]
    );
    assert_eq!(
        fixture.key(&st, Key::Delete, Modifiers::NONE),
        [Intent::RemoveMany(vec![2, 3])]
    );
    // Locked, they do nothing.
    st.locked = true;
    assert_eq!(fixture.key(&st, Key::Delete, Modifiers::NONE), []);
}

#[test]
fn a_row_let_go_of_is_not_the_one_delete_takes() {
    let fixture = Fixture::new();
    let data = rows();
    let several = chosen(&[2, 3]);
    let mut st = state(&data);
    st.pick = &several;
    open_sections(&fixture, &data);
    let out = fixture.settle(&st, None);
    let let_go = out.placement.rows[2].row.center();
    assert_eq!(
        fixture.click_with(&st, let_go, Modifiers::COMMAND),
        [Intent::Choose(Pick {
            ids: vec![2],
            anchor: Some(3),
        })]
    );
    let one = chosen(&[2]);
    st.pick = &one;
    assert_eq!(
        fixture.key(&st, Key::Delete, Modifiers::NONE),
        [Intent::Remove(2)]
    );
}

#[test]
fn a_drag_of_one_chosen_row_brings_the_others() {
    let fixture = Fixture::new();
    let data = rows();
    let several = chosen(&[2, 4]);
    let mut st = state(&data);
    st.pick = &several;
    open_sections(&fixture, &data);
    let out = fixture.settle(&st, None);
    let grip = out.placement.rows[3].row.center();
    let header = out.placement.rows[4].row.center();
    let mut intents = Vec::new();
    for events in [
        vec![Event::PointerMoved(grip)],
        vec![button(grip, true)],
        vec![Event::PointerMoved(grip + Vec2::new(0.0, 8.0))],
        vec![Event::PointerMoved(header)],
        Vec::new(),
        vec![button(header, false)],
        Vec::new(),
    ] {
        intents.extend(fixture.frame(&st, events).intents);
    }
    assert_eq!(intents, [Intent::Order(vec![1, 3, 5, 2, 4])]);
}

#[test]
fn a_plain_click_and_a_click_on_nothing_let_the_choice_go() {
    let fixture = Fixture::new();
    let data = rows();
    let several = chosen(&[2, 3]);
    let mut st = state(&data);
    st.pick = &several;
    open_sections(&fixture, &data);
    let out = fixture.settle(&st, None);
    assert_eq!(
        fixture.click(&st, out.placement.rows[1].row.center()),
        [Intent::Select {
            id: 2,
            double: false
        }]
    );
    let below = out.parts.list.center_bottom() - Vec2::new(0.0, 12.0);
    assert_eq!(fixture.click(&st, below), [Intent::Choose(Pick::default())]);
}

#[test]
fn the_menu_of_several_rows_only_moves_and_removes_them() {
    let fixture = Fixture::new();
    let data = rows();
    let several = chosen(&[2, 3]);
    let mut st = state(&data);
    st.pick = &several;
    open_sections(&fixture, &data);
    let listed: Vec<MenuAction> = open_row_menu(&fixture, &st, 1)
        .into_iter()
        .map(|(action, _)| action)
        .collect();
    assert_eq!(
        listed,
        [
            MenuAction::StepMany(true),
            MenuAction::StepMany(false),
            MenuAction::RemoveMany
        ]
    );
}

#[test]
fn the_row_just_added_scrolls_into_view() {
    let fixture = Fixture::new();
    let data: Vec<Row<'static>> = (1..=60).map(|id| row(id, Kind::Song, "Música")).collect();
    let state = state(&data);
    let shows = |out: &Out, index: usize| {
        let row = out.placement.rows[index].row;
        out.parts.list.contains_rect(row)
    };
    let out = fixture.settle(&state, None);
    assert!(!shows(&out, 55));
    reveal_run_row(&fixture.ctx, 56);
    for _ in 0..120 {
        let _ = fixture.frame(&state, Vec::new());
    }
    assert!(shows(&fixture.settle(&state, None), 55));
    // Once only: the list is the operator's again.
    assert!(shows(&fixture.settle(&state, None), 55));
}

#[test]
fn the_arrows_choose_the_next_row_and_open_nothing() {
    let fixture = Fixture::new();
    let data = rows();
    open_sections(&fixture, &data);
    let st = state(&data);
    let out = fixture.settle(&st, None);
    let at = out.placement.rows[1].row.center();
    assert_eq!(
        fixture.click(&st, at),
        [Intent::Select {
            id: 2,
            double: false
        }]
    );
    let go = |st: &State<'_>, key, modifiers| fixture.key(st, key, modifiers);
    let one = |id| [Intent::Choose(chosen(&[id]))];
    assert_eq!(go(&st, Key::ArrowDown, Modifiers::NONE), one(3));
    let picked = chosen(&[3]);
    let mut st = st;
    st.pick = &picked;
    assert_eq!(
        go(&st, Key::ArrowDown, Modifiers::SHIFT),
        [Intent::Choose(Pick {
            ids: vec![3, 4],
            anchor: Some(3),
        })]
    );
    assert_eq!(
        go(&st, Key::Enter, Modifiers::NONE),
        [Intent::Select {
            id: 4,
            double: true
        }],
        "Enter is the double click"
    );
    // Through the header, and no further than the ends.
    assert_eq!(go(&st, Key::ArrowDown, Modifiers::NONE), one(5));
    assert_eq!(go(&st, Key::ArrowDown, Modifiers::NONE), []);
    // Enter folds the section above; the arrows then step over its rows.
    for id in [4, 3, 2, 1] {
        assert_eq!(go(&st, Key::ArrowUp, Modifiers::NONE), one(id));
    }
    assert_eq!(go(&st, Key::ArrowUp, Modifiers::NONE), []);
    assert_eq!(go(&st, Key::Enter, Modifiers::NONE), []);
    fixture.settle(&st, None);
    assert_eq!(go(&st, Key::ArrowDown, Modifiers::NONE), one(5));
    // Locked, they only move the keyboard.
    st.locked = true;
    fixture.settle(&st, None);
    assert_eq!(go(&st, Key::ArrowUp, Modifiers::NONE), []);
    assert_eq!(go(&st, Key::Enter, Modifiers::NONE), [], "it unfolds");
    fixture.settle(&st, None);
    assert_eq!(go(&st, Key::ArrowDown, Modifiers::NONE), []);
    assert_eq!(
        go(&st, Key::Enter, Modifiers::NONE),
        [Intent::Select {
            id: 2,
            double: true
        }]
    );
}

#[test]
fn a_new_run_order_starts_folded() {
    let fixture = Fixture::new();
    let data = two_sections();
    let out = fixture.settle(&state(&data), None);
    let shown: Vec<usize> = out.placement.rows.iter().map(|row| row.index).collect();
    assert_eq!(shown, [0, 2], "only the headers show");
    assert!(out.placement.get(1).is_none());
    assert!(out.placement.get(3).is_none());
}

#[test]
fn a_fold_choice_survives_a_restart() {
    let fixture = Fixture::new();
    let data = two_sections();
    open_sections(&fixture, &data);
    let open = fixture.settle(&state(&data), None);
    assert!(open.placement.get(1).is_some());
    let header = open.placement.rows[0].row;
    let _ = fixture.click(&state(&data), caret_center(header, fixture.metrics));
    let folded = fixture.settle(&state(&data), None);
    assert!(folded.placement.get(1).is_none());
    // A new context with the same persisted memory is a restart of the view.
    let again = Fixture {
        ctx: fixture.ctx.clone(),
        tr: Tr::new("pt-BR"),
        rect: fixture.rect,
        bar: fixture.bar,
        metrics: fixture.metrics,
    };
    let kept = again.settle(&state(&data), None);
    assert!(kept.placement.get(1).is_none(), "Louvor stays folded");
    assert!(kept.placement.get(3).is_some(), "Palavra stays open");
}

#[test]
fn a_plain_click_on_the_whole_header_folds_and_opens_it() {
    let fixture = Fixture::new();
    let data = two_sections();
    let out = fixture.settle(&state(&data), None);
    let header = out.placement.rows[0].row;
    let name = Pos2::new(header.center().x, header.center().y);
    assert!(fixture.click(&state(&data), name).is_empty());
    let opened = fixture.settle(&state(&data), None);
    assert!(opened.placement.get(1).is_some());
    assert!(fixture.click(&state(&data), name).is_empty());
    let folded = fixture.settle(&state(&data), None);
    assert!(folded.placement.get(1).is_none());
}

#[test]
fn plus_on_a_folded_section_adds_without_opening_it() {
    let fixture = Fixture::new();
    let data = two_sections();
    let out = fixture.settle(&state(&data), None);
    let header = out.placement.rows[0].row;
    let parts = row_parts(header, true, true, true, fixture.metrics);
    let plus = parts.plus.expect("folded header has +");
    assert!(fixture.click(&state(&data), plus.center()).is_empty());
    assert!(egui::Popup::is_any_open(&fixture.ctx));
    let folded = fixture.settle(&state(&data), None);
    assert!(
        folded.placement.get(1).is_none(),
        "the + does not open the section"
    );
    let pad = fixture.metrics.space(patmos_kit::space::SM);
    let pos = Pos2::new(
        plus.left() + pad + fixture.metrics.px(RUN_ADD_MENU_W) * 0.5,
        plus.bottom() + pad + 15.0,
    );
    assert_eq!(
        fixture.click(&state(&data), pos),
        [Intent::Add {
            section: Some(1),
            library: Library::Songs
        }]
    );
}

#[test]
fn opening_one_section_folds_the_other_until_the_option_is_off() {
    let fixture = Fixture::new();
    let data = two_sections();
    open_sections(&fixture, &data);
    let mut st = state(&data);
    st.one_open = true;
    let header = fixture.settle(&st, None).placement.rows[2].row;
    let _ = fixture.click(&st, caret_center(header, fixture.metrics));
    let _ = fixture.settle(&st, None);
    // Palavra was open; folding it leaves Louvor as it was.
    let _ = fixture.click(&st, caret_center(header, fixture.metrics));
    let one = fixture.settle(&st, None);
    assert!(one.placement.get(3).is_some(), "Palavra opens");
    assert!(
        one.placement.get(1).is_none(),
        "Louvor folds when Palavra opens"
    );
    st.one_open = false;
    let louvor = one.placement.rows[0].row;
    let _ = fixture.click(&st, caret_center(louvor, fixture.metrics));
    let both = fixture.settle(&st, None);
    assert!(both.placement.get(1).is_some());
    assert!(both.placement.get(3).is_some());
}

#[test]
fn the_live_section_opens_once_and_stays_folded_through_its_next_items() {
    let fixture = Fixture::new();
    let mut data = two_sections();
    data.insert(2, row(5, Kind::Song, "Música B"));
    data[1].live = true;
    let first = fixture.settle(&state(&data), None);
    assert!(
        first.placement.get(1).is_some(),
        "the live section opens at first"
    );
    let header = first.placement.rows[0].row;
    let _ = fixture.click(&state(&data), caret_center(header, fixture.metrics));
    let folded = fixture.settle(&state(&data), None);
    assert!(folded.placement.get(1).is_none());
    // The next item of the same section does not open it again.
    data[1].live = false;
    data[2].live = true;
    let again = fixture.settle(&state(&data), None);
    assert!(again.placement.get(1).is_none());
    data[2].live = false;
    data[4].live = true;
    let other = fixture.settle(&state(&data), None);
    assert!(
        other.placement.get(4).is_some(),
        "another section going live opens"
    );
}

#[test]
fn a_locked_run_order_folds_and_offers_neither_plus() {
    let fixture = Fixture::new();
    let data = two_sections();
    let mut locked = state(&data);
    locked.locked = true;
    let out = fixture.settle(&locked, None);
    let header = out.placement.rows[0].row;
    let parts = row_parts(header, true, false, true, fixture.metrics);
    let plus = parts.plus.expect("the room stays");
    assert!(fixture.click(&locked, plus.center()).is_empty());
    assert!(!egui::Popup::is_any_open(&fixture.ctx));
    assert!(fixture.click(&locked, header.center()).is_empty());
    let opened = fixture.settle(&locked, None);
    assert!(opened.placement.get(1).is_some(), "locked still folds");
    let add = opened.placement.sections;
    let add_w = fixture.metrics.px(RUN_HEAD_ADD_W);
    let button = Pos2::new(add.right() - add_w * 0.5, add.center().y);
    assert!(
        fixture.click(&locked, button).is_empty(),
        "locked does not offer + Seção"
    );
}

#[test]
fn items_before_the_first_section_stay_in_sight() {
    let fixture = Fixture::new();
    let data = vec![
        row(9, Kind::Song, "Antes"),
        row(1, Kind::Section, "Louvor"),
        row(2, Kind::Song, "Música A"),
    ];
    let out = fixture.settle(&state(&data), None);
    assert!(out.placement.get(0).is_some(), "the loose item stays");
    assert!(out.placement.get(1).is_some());
    assert!(out.placement.get(2).is_none());
}

#[test]
fn a_new_section_opens_and_the_header_adds_one() {
    let fixture = Fixture::new();
    let data = two_sections();
    let out = fixture.settle(&state(&data), None);
    let add = out.placement.sections;
    let add_w = fixture.metrics.px(RUN_HEAD_ADD_W);
    let button = Pos2::new(add.right() - add_w * 0.5, add.center().y);
    assert_eq!(
        fixture.click(&state(&data), button),
        [Intent::NewSection { after: None }]
    );
    let mut armed = state(&data);
    armed.name_edit = Some(3);
    let named = fixture.settle(&armed, None);
    assert!(
        named.placement.get(3).is_some(),
        "the new section opens so its name can be typed"
    );
}

#[test]
fn a_revealed_row_opens_its_folded_section() {
    let fixture = Fixture::new();
    let data = two_sections();
    let _ = fixture.settle(&state(&data), None);
    reveal_run_row(&fixture.ctx, 2);
    let out = fixture.settle(&state(&data), None);
    assert!(out.placement.get(1).is_some());
}
