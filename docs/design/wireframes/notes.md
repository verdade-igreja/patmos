# Wireframes: every prep screen, redesigned

These are mid-detail wireframes for the screens that parts 01–03 did not cover. Each answers the findings in [critique.md](critique.md) and the flow review in [flows.md](flows.md).

- **Design size:** they are drawn at 1280×680, the size of the 1366×768 laptop. A 1920×1080 screen shows the same picture at scale 1.5 ([flows.md § Scale](flows.md#scale-research-and-the-proposal)).
- **Source:** `crates/patmos/src/app/design/wire/`
- **Render:** `cargo run -p patmos --features design -- --design wire --screenshots target/design/wire`
- **Frozen copies:** `reference/` holds pt-BR and en.
- **Markers:** the red numbered markers on the PNGs match the table below.

## Decided by the owner (2026-12-16)

- **Pages save by themselves.** The song and lyrics-look pages save as you type. Ctrl+Z undoes, and "Pronto" (Esc) leaves.
- **Four menu roots.** Roteiro, Biblioteca, Configurações and Ver. Under 1600 points they fold into "Menu", as today.
- **Settings are not blocked during a service.** Configurações opens like any page, and the output keeps running.
- **Scale at 1080.** This was sent for research. The proposal is in [flows.md](flows.md): `MAX_SCALE` 1.5, plus a "Tamanho" setting.

## One rule for every page

Every prep screen opens as a **page in the centre column** (724 points wide):

- The run order stays on the left, and Programa / Próximo stay on the right.
- The F-keys stay on top.
- The centre header holds "← Voltar" (Esc), the title and at most one control on the right (a target, a version switch, "•••").

A page has a list on the left (200–300 points) and a work area that shows the result as it will look. Its foot bar is 56 points tall:

- on the left, a muted hint;
- on the right, one blue action with its key cap, with at most one plain action beside it.

Colour keeps its meaning:

- **Blue:** the action, or the choice.
- **Amber:** live.
- **Red:** status only (and the markers).

"New" is a dashed row at the end of its list. Delete goes into "•••".

## The markers

| # | Screen | What it specifies |
|---|---|---|
| 1 | all | "← Voltar" closes the page and returns the centre to the open item. Esc does the same ([Esc order](flows.md#esc-in-order)). |
| 2 | Biblioteca | Músicas, Slides, Mídia and Anúncios are tabs of one page. It reopens on the last tab, and Ctrl+F opens it on Músicas from anywhere. |
| 3 | Biblioteca, Nova música | "Adicionando em SEÇÃO ▼" comes from the run order's "Adicionar" that opened the page. It is a menu of the open sections. |
| 4 | Músicas | One click selects and shows the song on the right, as it will look: version, arrangement and slides. Ctrl/Cmd+click picks several. |
| 5 | Músicas, Mídia, Anúncios | The main action is named after the section, and Enter does it. A double click or a drag onto a run order section does it too. |
| 6 | Músicas | "Mostrar agora" opens the song in the centre without adding it (task 5). |
| 7 | Músicas | "+ Nova música" closes the list and opens the paste page. |
| 8 | Música | The version is a page-level switch, in the header. "+" adds a version. "•••" holds Aparência, Duplicar and Excluir. |
| 9 | Música | The lyrics are plain text, and `[Verso]` / `[Refrão]` / `[Ponte]` lines start a section. "Estrofe · 2 linhas · 3 · 4" sits under the lyrics it splits. |
| 10 | Música | The arrangement is chips you drag. "+" adds a section, and dragging a chip out removes it. The slides update as you type, and the chosen chip outlines its slides. |
| 11 | Nova música | Paste anything. The first line becomes the title, and blank lines and "Refrão:" labels make sections. |
| 12 | Nova música | Patmos shows what it found: the sections, with repeats linked to the first instance. The volunteer checks; they don't type. |
| 13 | Fora do roteiro | The song is in the centre like any run order song, marked "fora do roteiro". Back drops it, and it stays in today's history. |
| 14 | Fora do roteiro | "Adicionar em Louvor" keeps it in the run order, in the section last used. |
| 15 | Mídia | Collections are chips over the grid. Drag an item onto one to file it. The per-item Culto / Infantil toggles go away. |
| 16 | Mídia | A grid of 16:9 thumbnails, three across. Videos carry "▶ 0:32", and items already in today's run order carry "no roteiro". |
| 17 | Mídia | "Usar como fundo" sends an image or video to Fundos (task 4), next to the main add. |
| 18 | Anúncios | The list shows where · how · how long. The one on air carries the amber "NO AR". |
| 19 | Anúncios | The preview shows the announcement on the output. The page has no Publicar / Parar: an announcement goes on air from the run order, and F6 clears them all. |
| 20 | Aparência da letra | The preview is the largest thing on the page. "Verso curto / longo" tries both lengths. |
| 21 | Aparência da letra | The looks are chips on top. The inspector opens one group at a time, and each closed group shows a summary. |
| 22 | Roteiros | Upcoming, with today first, then past. The open one is amber with "aberto". A right-click copies one. |
| 23 | Roteiros | A new run order starts from a template card that shows its sections, then day, time and name. "Editar modelos…" is a link. |
| 24 | Configurações | One page with a grouped list and a status dot per row. A red or amber row also lights a dot on the "Configurações" menu root. |
| 25 | Telas | The screens are drawn, and the chosen one is outlined in blue. "Mostrar teste na tela" puts a test pattern on it. |
| 26 | Esta janela | "Tamanho: Automático · 100 % · 125 % · 150 %". Automático fits the window (1.5× on 1920×1080). |
| 27 | Gravar tempos | The line to mark is in Hero, with "depois:" under it and a progress bar. Below it is one 60-point blue key with the Espaço cap, and Desfazer next to it. While recording, the F-key strip dims. |
