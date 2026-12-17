# Wireframes: every prep screen, redesigned

These are mid-detail wireframes for the screens that parts 01–03 did not cover. Each one answers the findings in [critique.md](critique.md).

- **Source:** `crates/patmos/src/app/design/wire/`
- **Render:** `cargo run -p patmos --features design -- --design wire --screenshots target/design/wire`
- **Frozen copies:** `reference/` holds pt-BR and en at 1080.
- **Markers:** the red numbered markers on the PNGs match the numbers below.

## One rule for every page

Every prep screen opens as a **page in the centre column**:

- The run order stays on the left, and Programa / Próximo stay on the right.
- The F-keys stay on top.
- The centre header gains "← Voltar" (Esc) and the page title.

A page has at most three zones:

- **A list on the left**, between 190 and 470 px wide. "New" is a dashed row at the end of the list.
- **The work area on the right.** It shows the choice as it will look on the wall.
- **A foot bar, 64 px tall:**
  - on the left, a muted hint about how the page works;
  - on the right, the one blue action with its key cap.

Colour keeps its meaning:

- **Blue:** the one action, or the choice.
- **Amber:** live.
- **Red:** status only (and the notes).

Delete and other rare actions go into "•••".

## The markers

| # | Screen | What it specifies |
|---|---|---|
| 1 | all | "← Voltar" closes the page and returns the centre to the open item. Esc does the same. |
| 2 | Biblioteca | Músicas, Slides, Mídia and Anúncios are tabs of one Biblioteca page, which replaces four menu roots. The page reopens on the last tab used. |
| 3 | Biblioteca | The "Adicionando em" chip comes from the run order's "Adicionar" row that opened the page. It is a menu of the open sections, and only the section can be changed here. |
| 4 | Músicas | The list rows are 52 px tall: title, artist and, on the right, key · number of slides. "no roteiro" is a neutral badge, never a colour. |
| 5 | Músicas | The selected song shows as it will look: versions, the arrangement (read only) and its first six slides in 16:9. |
| 6 | Músicas, Mídia, Anúncios | One primary action, labelled with the section, plus Enter. A double click adds too, and a drag onto a run order section adds there. |
| 7 | Música | The lyrics are plain text, and `[Verso]` / `[Refrão]` / `[Ponte]` lines start a section. "Cada slide" (Estrofe, 2, 3 or 4 lines) sits under the lyrics it splits. |
| 8 | Música | The arrangement is chips you drag. "+ seção" adds one, and dragging a chip out removes it. The slides below update as you type. |
| 9 | Música | The page saves by itself: "Alterações salvas", with Ctrl+Z to undo. "Pronto" (Esc) leaves. Deleting the song, or a version, goes in "•••". |
| 10 | Mídia | Collections (Culto, Infantil) are a left rail. Drag an item onto one to file it. The per-item toggles go away. |
| 11 | Mídia | A grid of 16:9 thumbnails, four across. Videos carry "▶ 0:32", and items in today's run order carry "no roteiro". |
| 12 | Anúncios | The list shows each announcement's where · how · how long. The one on air carries the amber "NO AR". |
| 13 | Anúncios | The preview shows the announcement over the output, where and how it will run. The page has no Publicar / Parar: it goes on air from the run order, and F6 clears all. |
| 14 | Anúncios | The action adds the announcement to the Avisos section. |
| 15 | Aparência da letra | The preview is the largest thing on the page. "Testar com" switches between a short and a long line. |
| 16 | Aparência da letra | The inspector opens one group at a time. Each closed group shows a one-line summary. |
| 17 | Roteiros | Run orders are listed by date: upcoming, then past. The open one carries the amber outline and "aberto". |
| 18 | Roteiros | A new run order starts from a template card that shows its sections, or from blank, or from a copy. Then the day, time and name. "Editar modelos…" is a link, not a button. |
| 19 | Configurações | One page, with the list grouped into Telas e som, Conexões and Sistema. Each row has a status word and dot (dark cockpit: only problems have colour). |
| 20 | Tela de saída | The screens are drawn, and the chosen one is outlined in blue. "Mostrar teste nesta tela" puts a test pattern on it. |
| 21 | Gravar tempos | The line to mark is in Hero, with "depois:" under it and a progress bar for the song. |
| 22 | Gravar tempos | One 72 px blue key with the Espaço cap inside, and Desfazer (⌫) next to it. |

## Open questions for the user

1. **Scale at 1080.** The window is drawn at scale 1 (13 px body). Should a 1080 screen draw at 1.25?
2. **Autosave.** The song and text-look pages save by themselves, with undo, instead of having Salvar. Do we keep Salvar for volunteers who expect it?
3. **Menus.** The menus are Roteiro, Biblioteca, Configurações and Ver. Are we OK with four roots instead of seven?
4. **Settings during a service.** Configurações opens as a page like the rest. Should it be blocked while a service is live, or only warn?
