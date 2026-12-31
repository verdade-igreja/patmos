# 15 UX audit, 2026-12-26

The goal, in the owner's words: Patmos should be "fast and hyper easy to use". This part maps
what stands between today's app (0.11.1, 3911c92) and that goal, one ticket per problem.

## How it was done

- Every ticket was checked against the eight volunteer tasks and the critique walk in
  [principles.md](../principles.md).
- Screens were read from fresh design-harness PNGs (main, centre, monitors, run order, song,
  library, run orders, settings, recording, fundo editor), in pt-BR and English, at 1080 or 680.
- Behaviour was read from the code. File and line references are from 3911c92.
- **Not done:** no live run with a projector, no Mac or Windows, no real volunteer. Ticket 38 is
  that test: it checks these tickets against real use.

## Priorities

- **P1:** can go wrong in front of the audience, lose work, or block one of the eight tasks.
- **P2:** slows the operator down or makes them stop and think.
- **P3:** polish.

"direct" can be built from the ticket. "draft" needs a design screen approved first. "owner" starts with
a question only the owner can answer. The owner answered the first six (02, 12, 22, 38, 39, 47) on 2026-12-27; each answer is in its
ticket.

## Tiers

The order to build in. Tier 1 was approved for building and release on 2026-12-27.

1. **Safe on air:** nothing goes wrong in front of the church and no work is lost. 01, 02, 03, 04, 05, 06, 07, 08, 39, 48, 51, 53, 58, 60, 61, 85.
2. **Easy to operate:** the other P1s, and the two P2s the volunteer test needs. 09, 10, 11, 13, 16, 17, 18, 20, 21, 25, 38, 40, 59, 62. Then 71, 72 and 74 to 83 and 86, asked for by the owner on 2026-12-27.
3. **Faster and clearer:** the other P2s. 12, 14, 15, 19, 22, 23, 24, 26, 27, 28, 29, 30, 31, 34, 35, 41, 42, 44, 45, 46, 49, 50, 52, 54, 55, 56, 57, 63, 64, 65, 66, 67, 68, 70, 73, 84, 87. The owner asked for 73 and 84 on 2026-12-27.
4. **Polish:** every P3. 32, 33, 36, 37, 43, 47, 69.

An independent reviewer read the code and the first 57 tickets on 2026-12-27. It gave tickets 58 to
69 and corrected 01, 02, 04, 07, 08, 10, 15, 20, 22, 34, 38, 39, 40, 46, 48, 50, 51, 53 and 57.
64 and 68 wait for the owner's answer.

What was looked at, and what was found fine, is in [coverage.md](coverage.md). Every finding of
the audit is a ticket here. Use with real volunteers and hardware (38, 05, 06, 34) can add more.

The owner approved the drafts of 09, 10, 11, 13, 20, 25, 40, 73, 79, 81, 83, 84 and 86 on
2026-12-27. `reference/` keeps the Portuguese pictures; the design harness draws the English ones.

| # | Ticket | Tier | Priority | Size | Blocked by | Design |
|---|---|---|---|---|---|---|
| [01](tickets/01-black-works-everywhere.md) | Preto (F3) works in every state | 1 | P1 | M | none | direct |
| [02](tickets/02-f1-does-not-end-the-show.md) | F1 must not end the show by accident | 1 | P1 | S | 04 | direct |
| [03](tickets/03-alt-arrows-conflict.md) | Alt + ↑/↓ on a run-order row moves the live slide | 1 | P1 | S | none | direct |
| [04](tickets/04-undo-everywhere.md) | "Desfazer" for everything that can be reversed | 1 | P1 | L | none | direct |
| [05](tickets/05-projector-plugged-late.md) | Notice when the projector is plugged in or drops | 1 | P1 | L | none | direct |
| [06](tickets/06-keep-the-computer-awake.md) | The computer must not sleep during a service | 1 | P1 | M | none | direct |
| [07](tickets/07-closing-while-live.md) | Ask before closing Patmos with something on air | 1 | P1 | S | none | direct |
| [08](tickets/08-fundo-editor-keeps-work.md) | The fundo editor throws work away silently | 1 | P1 | S | 04 | direct |
| [09](tickets/09-previous-next-always-there.md) | Big Anterior and Próximo, always in the same place | 2 | P1 | M | none | draft |
| [10](tickets/10-mark-the-next-slide.md) | Show which slide comes next | 2 | P2 | S | none | draft |
| [11](tickets/11-show-section-keys.md) | Show the 1–9 keys that jump to a section | 2 | P2 | S | none | draft |
| [12](tickets/12-on-to-the-next-item.md) | Go to the next run-order item from the keyboard | 3 | P2 | M | 09, 10 | direct |
| [13](tickets/13-more-slides-on-a-laptop.md) | Slides first on a small laptop | 2 | P1 | M | none | draft |
| [14](tickets/14-bar-tells-the-truth.md) | F keys are lit only when they do something | 3 | P2 | S | 01 | direct |
| [15](tickets/15-one-name-for-black.md) | One word for each thing | 3 | P2 | S | none | direct |
| [16](tickets/16-search-inside-lyrics.md) | Find a song by a line of its lyrics | 2 | P1 | M | 18 | direct |
| [17](tickets/17-search-to-wall-by-keyboard.md) | From Ctrl+F to the song without the mouse | 2 | P1 | M | none | direct |
| [18](tickets/18-fast-library.md) | Músicas stays instant with thousands of songs | 2 | P1 | M | none | direct |
| [19](tickets/19-show-now-for-everything.md) | "Mostrar agora" for media and decks too | 3 | P2 | M | 59 | direct |
| [20](tickets/20-a-song-has-its-own-background.md) | Give a song its own background | 2 | P1 | M | none | draft |
| [21](tickets/21-import-plain-lyrics.md) | Import ordinary lyrics files | 2 | P1 | M | none | direct |
| [22](tickets/22-import-from-propresenter.md) | Bring songs from ProPresenter | 3 | P2 | L | 21, 50 | direct |
| [23](tickets/23-manage-run-orders.md) | Rename, delete and copy run orders in plain sight | 3 | P2 | M | 04, 53 | draft |
| [24](tickets/24-run-templates-page.md) | Bring "Modelos de roteiro" up to the design | 3 | P2 | M | none | draft |
| [25](tickets/25-first-run-and-empty-states.md) | The first five minutes | 2 | P1 | M | 05, 21 | draft |
| [26](tickets/26-plain-error-messages.md) | Error messages a volunteer can act on | 3 | P2 | M | none | direct |
| [27](tickets/27-notices-in-order.md) | Notices that do not vanish or pile up | 3 | P2 | M | none | direct |
| [28](tickets/28-text-look-on-air-warning.md) | Say when an edit changes the wall | 3 | P2 | S | none | draft |
| [29](tickets/29-true-slide-previews.md) | Slide previews show the real slide | 3 | P2 | M | none | direct |
| [30](tickets/30-shortcuts-page.md) | One page with every shortcut | 3 | P2 | M | 02, 03 | draft |
| [31](tickets/31-phone-page.md) | Connecting a phone in three steps | 3 | P2 | M | none | draft |
| [32](tickets/32-obs-page.md) | OBS page in the order people do it | 4 | P3 | M | none | draft |
| [33](tickets/33-settings-list-status.md) | Settings list: status you can read | 4 | P3 | S | none | direct |
| [34](tickets/34-phone-remote.md) | The phone during a service | 3 | P2 | M | 01, 15 | draft |
| [35](tickets/35-fundos-strip-calm.md) | A calmer Fundos strip | 3 | P2 | S | 15 | draft |
| [36](tickets/36-fundo-editor-words.md) | Plain words in the fundo editor | 4 | P3 | S | none | direct |
| [37](tickets/37-remove-dead-choices.md) | Remove choices that do nothing | 4 | P3 | S | none | direct |
| [38](tickets/38-five-minute-test.md) | Watch a volunteer use it | 2 | P1 | S | 01, 04, 09, 10, 11, 13, 17, 20, 59 | direct |
| [39](tickets/39-emet-keeps-local-fixes.md) | Emet must not erase lyrics fixed in Patmos | 1 | P1 | M | none | direct |
| [40](tickets/40-ready-check.md) | "Tudo pronto?" before the service | 2 | P1 | M | 05 | draft |
| [41](tickets/41-backup-and-move.md) | Back up the library and move it to another computer | 3 | P2 | M | none | direct |
| [42](tickets/42-warn-on-duplicate-song.md) | Say when the song already exists | 3 | P2 | S | none | direct |
| [43](tickets/43-language-in-settings.md) | Choose the language in the app | 4 | P3 | S | none | direct |
| [44](tickets/44-say-why-it-is-dimmed.md) | Tips that explain a key, and why it is dimmed | 3 | P2 | S | 14 | direct |
| [45](tickets/45-video-time-left.md) | The live video's controls and time left, always in view | 3 | P2 | M | none | draft |
| [46](tickets/46-emet-services-in-roteiros.md) | Start from an Emet service where run orders are made | 3 | P2 | L | 23, 39, 62 | draft |
| [47](tickets/47-one-place-for-animated.md) | One place for fundo animado | 4 | P3 | M | 08, 35 | draft |
| [48](tickets/48-back-on-air-after-a-crash.md) | After a crash, one click puts the wall back | 1 | P1 | M | none | direct |
| [49](tickets/49-urgent-announcement.md) | An urgent announcement in seconds | 3 | P2 | M | 15, 19 | draft |
| [50](tickets/50-import-progress.md) | Show how far an import is, and let it stop | 3 | P2 | S | none | direct |
| [51](tickets/51-tally-knows-the-projector.md) | "AO VIVO" only when the church can see it | 1 | P1 | S | 05 | direct |
| [52](tickets/52-one-song-editor.md) | One place to change a song's arrangement | 3 | P2 | M | none | direct |
| [53](tickets/53-decks-stay-in-the-library.md) | A deck must not vanish from the library | 1 | P1 | L | 04 | direct |
| [54](tickets/54-rename-and-delete-in-library.md) | Rename media and collections, delete collections | 3 | P2 | S | 04 | direct |
| [55](tickets/55-photos-from-phones.md) | Accept the photos and videos people really send | 3 | P2 | M | 26 | direct |
| [56](tickets/56-prepare-while-live.md) | Prepare another run order while one is live | 3 | P2 | L | 23 | draft |
| [57](tickets/57-pdf-as-a-deck.md) | Open a PDF as a deck | 3 | P2 | M | 50, 53 | direct |
| [58](tickets/58-ask-before-the-wall-goes-dark.md) | Two more ways to empty the wall by accident | 1 | P1 | S | none | direct |
| [59](tickets/59-song-outside-a-locked-run-order.md) | Show a song outside a locked run order | 2 | P1 | M | none | direct |
| [60](tickets/60-show-the-version-chosen.md) | "Mostrar agora" must show the version chosen | 1 | P1 | S | none | direct |
| [61](tickets/61-keep-a-lyric-fix-being-typed.md) | A lyric fix being typed must not be lost | 1 | P1 | S | none | direct |
| [62](tickets/62-emet-service-in-its-own-run-order.md) | "Usar este culto" fills the wrong run order | 2 | P1 | M | 39 | direct |
| [63](tickets/63-marks-tell-black-and-frozen.md) | The live marks say when the wall is black or frozen | 3 | P2 | S | 51 | draft |
| [64](tickets/64-one-rule-for-black.md) | Putting another item on air while the wall is black | 3 | P2 | S | 01 | owner |
| [65](tickets/65-presentation-clickers.md) | A presentation clicker works without setup | 3 | P2 | S | 30 | direct |
| [66](tickets/66-phone-says-why-not.md) | The phone says when the computer refused | 3 | P2 | S | none | direct |
| [67](tickets/67-say-why-patmos-did-not-open.md) | Say why Patmos did not open | 3 | P2 | S | none | direct |
| [68](tickets/68-recording-not-lost-on-esc.md) | Leaving a timing recording must not throw it away | 3 | P2 | S | 04 | owner |
| [69](tickets/69-screen-reader-support.md) | Names for screen readers | 4 | P3 | M | none | direct |
| [70](tickets/70-compare-two-versions.md) | Compare the Emet lyrics with ours | 3 | P2 | M | 39 | draft |
| [71](tickets/71-remove-a-section-with-its-items.md) | Remove a section together with its items | 2 | P2 | S | 04 | direct |
| [72](tickets/72-select-with-shift-and-ctrl.md) | Select several items with Shift and Ctrl | 2 | P2 | M | 04, 18, 71 | direct |
| [73](tickets/73-sections-in-every-run-order.md) | A section that is in every roteiro | 3 | P2 | L | 04, 71 | built |
| [74](tickets/74-a-back-button-that-stands-out.md) | A "Voltar" that stands out | 2 | P2 | S | none | direct |
| [75](tickets/75-esc-goes-back-one-layer-at-a-time.md) | Esc goes back, one layer at a time | 2 | P1 | M | 17 | direct |
| [76](tickets/76-add-a-section-from-the-add-button.md) | "Adicionar" also adds a section | 2 | P2 | S | none | direct |
| [77](tickets/77-section-autoplay-inside-the-dots.md) | The section's autoplay goes inside "⋯" | 2 | P2 | S | none | direct |
| [78](tickets/78-checklist-grows-up-without-scrolling.md) | The checklist grows up, without scrolling | 2 | P2 | S | none | direct |
| [79](tickets/79-search-anything.md) | Search anything, from anywhere | 2 | P1 | L | 16, 17, 18, 75 | draft |
| [80](tickets/80-folded-fundos-shows-only-its-title.md) | A folded Fundos strip shows only its title and expand | 2 | P2 | S | none | direct |
| [81](tickets/81-new-song-title-author-and-split.md) | Nova música: title, author and lines per slide | 2 | P2 | M | none | draft |
| [82](tickets/82-arrow-keys-in-every-list.md) | Arrow keys move through every list | 2 | P2 | M | 17, 72 | none needed |
| [83](tickets/83-minimize-the-side-panels.md) | Minimize the left and the right panel | 2 | P2 | M | none | draft |
| [84](tickets/84-programa-floats-or-docks-left.md) | Programa as a mini window, or under the roteiro | 3 | P2 | L | 83 | draft |
| [85](tickets/85-projection-fills-a-quarter-on-windows.md) | The projection opens on a quarter of the screen on Windows | 1 | P1 | S | none | not needed |
| [86](tickets/86-fit-of-one-image-some-or-the-whole-deck.md) | Fit one image, the selected images, or the whole deck | 2 | P2 | M | none | draft |
| [87](tickets/87-a-fundo-animado-for-one-song.md) | A fundo animado for one song | 3 | P2 | M | 20 | direct |
| [92](tickets/92-turn-the-projection-off-from-programa.md) | Turn the projection off from Programa | 2 | P1 | S | none | direct |
| [93](tickets/93-roteiro-starts-folded-with-its-own-header.md) | The roteiro starts folded, with its own small header | 2 | P2 | M | none | built |
| [94](tickets/94-limpar-tudo-and-the-keys-of-the-bottom-bar.md) | "Limpar tudo", and the keys of the bottom bar on one side | 2 | P2 | S | none | built |

## Tickets that were already open elsewhere

- [14/14 Microphone beat](../14-fundo-editor/tickets/14-microphone-beat.md): deferred by the owner.
- `.scratch/phase-b/issues/09`: proof of the projector thread on Mac and Windows, waiting for the
  owner's results. It matters more than most tickets here: it is about the output itself.

## Looked at and left alone

- **UI above 100 % on large screens.** Research in [flows.md](../wireframes/flows.md) says 13 px is
  small on a 24" 1080 monitor, but the owner capped the UI at 100 %. Ticket 38 checks it.
- **Song graph and Auto.** Hidden on purpose.
- **Próximo as a picture.** Removed by the owner. Ticket 10 marks the next slide without it.
- **Bible verses, timers, stage display.** New features, not UX repairs. The goal is few features.
