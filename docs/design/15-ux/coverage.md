# Coverage of the UX audit

The critique walk of [principles.md](../principles.md), done on 2026-12-26 against 0.11.1. Each
row says what was looked at and where the findings went. "Fine" means looked at, nothing to do.

How: **R** = read from rendered PNGs, **C** = read from the code. The PNGs were pt-BR and
English; 960×510 was not looked at by eye, only its fit tests exist in the code. Every
current state the harness can draw was opened: `centre-today`, `monitors-today`, `today-panels`,
`fundos`, `fundo-editor`, `plugins-built`, `run-order-built` and `song`. The older drafts
(`fundos-a`, `fundos-b`, `centre`, `monitors`) are not the app and were left out, and so was the song
graph, which is hidden.

An independent reviewer then read the code and the tickets on 2026-12-27 and found what this walk had
missed: tickets 58 to 69.

The screens were read first. The lists in section 6 were read after them, and gave tickets 53 to
56, which no screen shows.

## 1. The eight tasks

| Task | Path today | Findings |
|---|---|---|
| 1 Move slides, jump to a section | arrows or Space; 1 to 9 | 09, 10, 11, 12, 13. The live slide stays in view in both lists: fine |
| 2 Clear or black | F2, F3 | 01, 02, 14, 15, 63, 64 |
| 3 Play a video | click the item, click the video | 40, 45 |
| 4 Change a song's background | Fundos, one click, for everything | 20, 35, 47 |
| 5 Song outside the run order | Ctrl+F, type, mouse, "Mostrar agora", click | 16, 17, 18, 19, 59, 60 |
| 6 Fix lyrics live | "Editar texto" on the slide | 01 (F3 while typing), 28, 39, 61, 70 |
| 7 Build the run order | Roteiros, then "Adicionar" | 03, 04, 23, 24, 46, 58, 62 |
| 8 Add a song by pasting | Músicas, Nova música | 21, 29, 42 |

## 2. States

| State | How | Findings |
|---|---|---|
| First start, empty library, nothing open | R C | 25, 43 |
| Song, deck, image, video or announcement open | R C | 10, 13, 19, 45, 49 |
| Page, sheet, dialog or menu over a live item | R C | 01, 08 |
| Click mode on and off | R C | 15 (its name) |
| Black, text hidden, frozen, projection hidden | R C | 01, 14, 44, 51, 63, 64 |
| Run order locked | R C | 19, 40, 44, 49, 59 |
| Projector missing, late or lost | C | 05, 40, 51 |
| Offline, phone lost, OBS refused | R C | 31, 32, 34, 66. The phone retries by itself: fine |
| Long work: import, export, download | R C | 50. Emet and the export show progress: fine |
| After a crash | C | 48 |

## 3. Every surface

| Surface | How | Findings |
|---|---|---|
| Top bar and menus | R C | 30, 51 |
| Bottom bar | R C | 01, 02, 09, 14, 44 |
| Run order column and Checklist | R C | 03, 04, 40 |
| Centre: slides, info, search | R C | 10, 11, 13, 29 |
| Right column | R C | 10, 45 |
| Fundos: strip, expanded, player | R C | 20, 35, 47 |
| Biblioteca: four tabs | R C | 15 to 19, 21, 22, 42, 49, 50, 53, 54, 57 |
| Song page, Nova música, Aparência da letra | R C | 28, 29, 42 |
| Old pages: Editar arranjo, Editar versão | R C | 52 |
| Fundo animado editor and export | R C | 08, 36 |
| Roteiros and Modelos de roteiro | R C | 23, 24, 46, 56 |
| Recording the timings | R C | 01, 68 |
| Configurações: Telas, Som, Atualizações | R C | 05, 33, 40, 41, 43. Atualizações: fine |
| Configurações: Celular, OBS, Emet, Fundo animado | R C | 31, 32, 39, 46, 47 |
| The phone's page | C | 34, 66 |
| The projection window | C | 01, 05, 06, 07 |
| Notices, errors and words | C | 15, 26, 27, 37, 67 |
| Keyboard, clickers and screen readers | C | 03, 17, 30, 65, 69 |

## 4. Colour

Amber is live and blue is selected on every screen, except: Modelos de roteiro (24), the phone
(34) and the settings dots, which have no mark besides colour (33).

## 5. Recovery

One key to black from every state: 01. Undo: 02, 04, 08. Crash: 48. Lost work: 08, 39, 41, 53, 61, 68. Esc
order: fine, except that a focused text field takes Esc before its page does, the reverse of
principles.md (17).

## 6. Check against lists taken from the code

Screens show what is there, not what is missing. So three lists were taken from the code and
compared with the tickets.

**What can be made, changed and removed in the app**

| Thing | New | Rename | Edit | Delete | Findings |
|---|---|---|---|---|---|
| Song | yes | yes | yes | asks | 04 |
| Song version | yes | yes | yes | asks | 04 |
| Media | yes | only from a run-order row | | asks | 54 |
| Collection | yes | no | yes | no | 54 |
| Deck | yes | only in the run order | only in the run order | vanishes by itself | 53 |
| Announcement | yes | yes | yes | asks | 04 |
| Text look | yes | yes | yes | asks | 04, 28 |
| Fundo animado | yes | yes | yes | asks | 08 |
| Run order | yes | no | yes | no | 23 |
| Run-order section and item | yes | yes | yes | no undo | 04 |
| Run-order template | yes | yes | yes | no | 24 |
| Checklist line | yes | no | tick | no undo | 04 |

**Every action the views can send** (the `Intent` and `Action` enums): each one belongs to a
surface in section 3.

**Every text in the pt-BR catalog**, read from start to end: 15, 25, 26, 37 and 56.

**Accepted file types**, drops and pickers: 21, 22, 55, 57. **Actions only behind a right click**: 23,
35, 54. **Phone commands** against the phone's buttons: 34. **File work and pickers** run off the
window thread: fine. The one known slow path is the song list (18).

## What this walk cannot show

These need people or hardware, and each has a ticket that asks for it: a real projector and cable
(05), sleep on each system (06), real phones (34), clickers (65), and a volunteer who has never seen Patmos (38).
