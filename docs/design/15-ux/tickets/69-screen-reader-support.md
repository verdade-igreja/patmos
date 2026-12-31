# 69 Names for screen readers

Status: open (built; waits for one try with a real screen reader)
Priority: P3
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

Patmos is built without egui's accessibility feature (`Cargo.toml`), so a screen reader finds nothing in the window. ui-guidelines §5 asks for labels.

## What

- Turn the feature on and measure what it costs in size and frame time (docs/speed.md).
- Buttons with only an icon get a name, from the tip they already have.

## Done when

- A test finds every icon button of the main screen by name.
- Tried once with Orca or Narrator. Write down which.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- eframe's `accesskit` feature is on. egui builds the tree only while a screen reader asks for it, so with
  none running a frame does no extra work.
- Cost in size, macOS arm64 release: 48,697,608 to 49,121,768 bytes (+424 KB, +0.9 %); stripped, 35,811,112
  to 36,109,032 (+298 KB). Linux also gains the AT-SPI crates (zbus); its size was not measured.
- Frame time with a screen reader running: not measured.
- Names: icon buttons already took theirs from the tip. Added: rows, tiles, cards and chips that a view paints
  itself; text boxes, drop-downs and sliders (from the `Field` caption or the caption the view paints,
  `patmos_kit::captioned`, else the hint); the window's own maximize and close buttons. A switch reads as a
  check box, on or off. Areas that only swallow clicks (scrims, sheets) are not offered as things to press.
- Tests: the main screen's icon buttons are found by name in pt-BR and English
  (`every_icon_button_of_the_main_screen_is_found_by_name`), and every control of every design screen has a
  name (`every_control_of_every_screen_has_a_name`). The three screens that only sketch a design
  (`library-new`, `plugins`, `fundo-editor`) are left out of it.

Only these tests, the kit's naming test, format and clippy were run, not the whole `scripts/check.sh`
(owner's instruction, 2026-12-31). The frame time with a screen reader on was not measured.

Choices:

- The output window has no accessibility tree: it shows what the church sees and has nothing to press. With
  the projector thread, eframe's adapter is only on the operator window.
- Scroll bars are egui's own and stay unnamed; the keyboard scrolls without them.
- Text that a view paints (headings, notices, the slide on air) is not read out. This ticket is about
  controls; reading the screen's text would be a ticket of its own.

Left to do:

- Try it once with Narrator (Windows), Orca (Linux) or VoiceOver (macOS) and write down which. Nothing was
  tried with a real screen reader, and no window was opened: the tests read the tree egui hands to the system.
  Check: Patmos still opens, Tab moves and is announced, Enter or the reader's press works on a button.
