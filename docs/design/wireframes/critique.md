# Every screen today: critique

What today's build looks like at 1920×1080, measured against [principles.md](../principles.md).

- The main window comes from the frozen parts 01–03.
- The 21 floating panels come from the `today-panels` design screen. Render them with:

  ```
  cargo run -p patmos --features design -- --design today-panels --screenshots target/design/today-panels
  ```

- The redesign answering these findings is in [notes.md](notes.md) and `reference/`.

## Across every panel

The same six faults show up on nearly every panel. Fixing them once, in a shared page frame, fixes most of the screens.

### Dimmed never gone: panels cover the service

- **Place:**
  - Músicas, Slides, Mídia, Anúncios, Editar versão, Editar arranjo, Modelos de letra, Novo roteiro, Abrir roteiro and the settings panels.
- **Today:**
  - Each panel is a sheet 1824 px wide over the whole window.
  - The run order, Programa and Próximo disappear behind it. The F-keys are the only live controls left in view.
  - A volunteer who opens Músicas during the sermon no longer sees what is on the screen.
- **Smallest change:**
  - Prep screens open as a page in the centre column, with "← Voltar" in the centre header.
  - The run order and the output column stay where they are.
  - `Centre.page` already exists for this.

### Few choices: four colours shout at once

- **Place:**
  - Every panel.
- **Today:**
  - Yellow "Criar novo…", green "Salvar" / "Adicionar", red "Fechar" / "Excluir" / "Parar", and blue selection.
  - Anúncios shows yellow, red, green and red side by side in its foot.
  - None of the four colours means what the doctrine gives it: amber is live, red is destructive, blue is the one action.
- **Smallest change:**
  - One blue primary action per page, at the bottom right, with its key (Enter / Esc).
  - "New" is a dashed row at the end of its list.
  - Delete goes into the "•••" menu.
  - Closing is "← Voltar" or Esc, never a red button.

### Big and fixed: controls stretch to fill the sheet

- **Place:**
  - Músicas ("Abertura / Louvor / Palavra" and "Criar nova música" span 1800 px).
  - Novo roteiro (three 600 px choices, then one at 900 px).
  - Anúncios (a 590 px-tall text box for one sentence).
  - Editar arranjo (three quarters empty).
- **Today:**
  - Widths come from the sheet, not from the content. Short labels float in long bars, and big areas stay empty under them.
- **Smallest change:**
  - Fixed columns: a list (330–470 px) on the left and the work area on the right.
  - Segmented controls are sized to their labels.
  - Text boxes are sized to what they hold.

### Recognition over recall: no pictures where pictures matter

- **Place:**
  - Músicas (titles only), Slides, Mídia (empty or black thumbnails), Modelos de letra (a black preview with the text in the corner).
- **Today:**
  - The volunteer chooses by name, with no view of what will appear on the wall.
- **Smallest change:**
  - Show the choice as it will look:
    - a song's slides as 16:9 thumbnails;
    - media as a 16:9 grid;
    - a text look as a large preview over a real background.

### Visible modes: the add target is a hidden row of buttons

- **Place:**
  - Músicas ("Adicionar em" with every section as a wide button).
- **Today:**
  - The section the song will join is chosen by three full-width buttons above the search box.
  - The run order's dashed "Adicionar" row (part 02) already knows the section, but the panel asks again.
- **Smallest change:**
  - The section comes from where the volunteer clicked "Adicionar".
  - It shows as one chip in the page header, "Adicionando em LOUVOR ▼", which can still be changed.

### Five minutes: one task split across three panels

- **Place:**
  - Song detail, then Editar versão, then Editar arranjo.
- **Today:**
  - Changing the order of a chorus takes three panels and two saves.
  - The arrangement is a row of "←", "→" and a red "Remover" over chips, separate from the lyrics it orders.
- **Smallest change:**
  - One song page: lyrics on the left; arrangement chips (drag to reorder) and the resulting slides on the right.
  - The page saves by itself.

## Panel by panel

### Músicas

- **Instant:**
  - Selecting a song shows nothing about it until "Detalhes".
  - Fix: a preview pane on the right with version, arrangement and slides.
- **Glance:**
  - "No roteiro" is a dark tag on a blue row, so it reads like part of the selection.
  - Fix: a neutral badge.
- **Few choices:**
  - "Importar pasta…" weighs the same as creating a song.
  - Fix: it moves into the "+ Nova" menu.

### Slides and Mídia

- **Few choices:**
  - Each media card has its own Culto / Infantil toggles, so 8 items carry 16 toggles.
  - Fix: collections in a left rail, with an item dragged onto a collection.
- **Recognition:**
  - Image thumbnails are empty boxes.
  - Fix: 16:9 thumbnails, plus a duration badge on videos.
- **Visible modes:**
  - "Nome da nova playlist" is a permanent field that sits idle.
  - Fix: a dashed "+ Nova coleção" row.

### Anúncios

- **One widget per kind:**
  - The panel has its own Publicar / Parar / Parar todos.
  - Part 03 decided that the centre publishes and F6 clears, so this is a second way to go on air.
  - Fix: remove them. The foot says "Vai ao ar pelo roteiro. F6 tira todos."
- **Recognition:**
  - Position and motion are words with no picture.
  - Fix: a preview of the output with the announcement where it will appear.
- **Big and fixed:**
  - A one-sentence announcement gets a 590 px text box.
  - Fix: a one-line field.

### Editar versão and Editar arranjo

- **Five minutes:**
  - These are the two halves of one task (see above).
- **Glance:**
  - The lyrics use `## V1 Verso` markup and an "Arranjo: V1 C V1 C B" line that the volunteer must keep in sync by hand.
  - Fix: `[Verso]` headers, with the arrangement as chips.
- **Still:**
  - "Salvar alteraçõ…" is truncated in its button.

### Modelos de letra

- **Few choices:**
  - About 25 controls are open at once in three columns: sliders for shadow X/Y and blur, four margins, and three colour swatches.
  - Fix: an inspector with one group open at a time (Texto open; Cores, Contorno e sombra, Posição and Fundo closed, each with a one-line summary).
- **Recognition:**
  - The preview is 300 px wide, in the corner, under "Criar novo modelo".
  - Fix: the preview is the biggest thing on the page.
- **Danger:**
  - "Excluir" is a full-width red bar under "Salvar".
  - Fix: it moves into "•••".

### Novo roteiro, Abrir roteiro, Tipos and Modelo

- **Five minutes:**
  - Four panels for one idea: the services.
  - Fix: one "Roteiros" page with upcoming and past services on the left and "Novo roteiro" on the right.
- **Recognition:**
  - "Domingo / Quarta / Ceia" are plain buttons.
  - Fix: cards that show the sections each template brings.
- **Few choices:**
  - "Criar novo modelo" (yellow) sits in the middle of the choice.
  - Fix: an "Editar modelos…" link under the cards.

### Settings: Tela de saída, Som, Celular, OBS, Diagnóstico, Atualizações, Plugins

- **Five minutes:**
  - Seven separate panels under one menu, each a small floating box with a red "Fechar".
  - Fix: one Configurações page with a left list grouped into Telas e som, Conexões and Sistema.
- **Dark cockpit:**
  - Nothing says which setting needs attention.
  - Fix: a status dot and word per row: OBS "sem conexão" red, Atualizações "nova versão" amber, the rest quiet.
- **Recognition:**
  - The monitor choice is two text buttons.
  - Fix: drawings of the screens, with the chosen one outlined.

### Gravar tempos

- This screen was already in the centre, which is the right place.
- **Glance:**
  - The current line, the next line and the countdown all have the same weight.
  - Fix: the current line in Hero, "depois:" in Title, and a progress bar.
- **Big and fixed:**
  - "Marcar (Espaço)" is green, a colour that means "saved" elsewhere.
  - Fix: blue primary, 72 px tall, with the Espaço keycap inside.

## The main window (parts 01–03)

These need a decision rather than a wireframe.

### Big and fixed: scale 1 at 1080 leaves the window small and empty

- **Place:**
  - The whole window.
- **Today:**
  - Body text is 13 px on a 1920×1080 screen seen from a booth.
  - About 500 px stays empty under Próximo, and the song grid fills a third of the centre.
- **Smallest change:**
  - Let the scale grow to 1.5, so a 1080 screen draws the 1280×680 design larger ([flows.md](flows.md#scale-research-and-the-proposal)).
  - Every part was designed through `Metrics`, so this is one number.

### Glance: the F-key labels are cut

- **Place:**
  - The top bar.
- **Today:**
  - "Tirar anúncios" / "Clear announcements" does not fit its 128 px key in English.
- **Smallest change:**
  - "Tirar anúncios" / "Clear notices", or keys sized to the longest label in both languages.

### Few choices: seven menu roots

- **Place:**
  - The top bar.
- **Today:**
  - Roteiro, Músicas, Slides, Mídia, Anúncios, Configurações, Ver.
- **Smallest change:**
  - Roteiro, Biblioteca, Configurações, Ver.
  - Biblioteca opens the library page on its last tab. Each of the four tabs is still one click away.
