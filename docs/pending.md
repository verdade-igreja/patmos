# Pending work

Asked for and not finished, as of 2026-12-31. Take a line out when it lands.

## Appearance of song slides

Design first; nothing is built.

- Editing how a song's slide looks must be obvious and easy to reach from the song. Today it is in
  the text looks ("modelos"), which the owner could not find.
- Moving the text (for example higher) must be easy.
- A change can be: for this time only, saved over the look, or saved as a new look.
- Proposal to draw: a visible "Aparência" button, a text preview in the output's shape where the
  text is dragged, and "Usar só desta vez" / "Atualizar o modelo" / "Salvar como novo".
- **Open:** does "for this time only" mean one section of the run order, or the whole service?

## Images fill the output screen

**Taken** by the session on the Linux computer, 2026-12-31.

- An image of another size should fill the output screen by default. Today the default is `fit`
  (`media.encaixe` and `deck_slides.encaixe` in `patmos-library`), so it letterboxes.
- The choice must be easy to make for a whole deck at once, and for one image from its right click.
  Start from what `patmos_core::Encaixe` and the deck editor already do.

## Desfazer on every editing screen

"Desfazer" stands beside "Voltar" on the song page and the text look page. Every other screen that
edits something needs it too (run order templates, the fundo editor, and the rest), and any change
made there must be undoable.

## Previews in the output's shape

**Taken** by the session on the Linux computer, 2026-12-31.

Every preview of what the screen will show takes the output monitor's shape. Done for the song
slides, the fundo and text look editors, Programa, the announcement preview and the background
file preview. Still to check: the video, image and announcement stage in the centre column, and the
deck's cards, which keep a 16:9 frame.

## One library

[design/16-library](design/16-library/notes.md): ticket 01 (the data) is built. Tickets 02 to 11
are not, except 07: a song keeps its own background (the wall and the pane still have to show it).
Each ticket's status line says where it stands.

## Release

`v0.15.0` shipped on 2026-12-31 without the changes landed later that day: the arrangement hidden,
search in the bottom bar, "Desfazer" beside "Voltar", the new app icon, the notice card and the
preview shapes. They need a next release.

## Small

The first two are **taken** by the session on the Linux computer, 2026-12-31.

- The Windows installer's side picture is still Inno Setup's own, not the app icon
  (`installer/patmos.iss`).
- On the design screen `song-page`, the "Alt ↑" and "Alt ↓" caps overlap
  (`app/design/bars.rs`, `live_keys`). The app itself is not affected.
- Library ticket 01: its search was never timed in release over 5,000 songs, and the "last used"
  order was never checked on a real library.
