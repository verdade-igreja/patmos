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

## Desfazer on every editing screen

"Desfazer" stands beside "Voltar" on the song page, the text look page, the run order templates,
every screen of the fundo editor, Configurações (switches and choices; not actions such as a backup, an
update or forgetting a phone) and the announcement editor (names, texts, place, motion and time;
not a new or a removed announcement). Still without it:

- What else is edited inside Biblioteca (versions, collections, names of files): with the
  [16-library](design/16-library/notes.md) tickets, which rebuild those screens.

## One library

[design/16-library](design/16-library/notes.md): ticket 01 (the data) is built. Tickets 02 to 11
are not, except 07: a song keeps its own background (the wall and the pane still have to show it).
Each ticket's status line says where it stands.

## Release

`v0.15.0` shipped on 2026-12-31 without the changes landed later that day: the arrangement hidden,
search in the bottom bar, "Desfazer" beside "Voltar" and on more editing screens, the new app
icon, the notice card and the preview shapes. They need a next release.

## Small

- Library ticket 01: its search was never timed in release over 5,000 songs, and the "last used"
  order was never checked on a real library.
