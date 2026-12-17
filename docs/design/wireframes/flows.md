# Screen flows: how the screens connect today, and what changes

This was read from the code on `main` (a09a675): `view/top_bar.rs`, `run_column.rs`, `library_panel.rs`, `keys.rs`, `mod.rs` and `view/window_metrics.rs`. The wireframes in `reference/` follow from it; the numbers in brackets are their markers (see [notes.md](notes.md)).

## How it is wired today

```mermaid
flowchart LR
  TB[Top bar: 7 roots] -->|Roteiro ▸| EV[Novo / Anterior / Tipos<br/>3 sheets]
  TB -->|Músicas ▸| SM[Biblioteca · Nova música · Nova versão · Modelos]
  TB -->|Slides, Mídia: click| LIB[Library panel<br/>covers the window]
  TB -->|Anúncios: click| AN[Announcements sheet<br/>own Publicar / Parar]
  TB -->|Configurações ▸| ST[7 separate panels]
  RO[Run order · Adicionar row] -->|menu: Música / Mídia / Slide| LIB
  RO -->|announcement row| AN
  SM --> LIB
  SM -->|Nova música| ED[Editar versão sheet]
  LIB -->|click a song| DET[Song detail] -->|Editar| ED
  DET -->|Arranjo| AR[Editar arranjo sheet]
  SM -->|Modelos| TM[Modelos de letra sheet]
  KEYS[Ctrl+F] -->|unless a sheet is open| LIB
```

What the code shows:

1. **Roots act in two ways.**
   - Four roots open a menu: Roteiro, Músicas, Configurações, Ver.
   - Three open a panel at once: Slides, Mídia, Anúncios (`Root::opens`).
   - The seven look the same, so a volunteer can't tell which kind a root is.
   - Under 1600 points they fold into one "Menu", which is what a 1366×768 laptop shows.
2. **The library has two selection models.**
   - Clicking a song opens its detail, and a second click unmarks it (`click_song`).
   - Clicking media or a deck toggles it in a multi-pick list (`library_panel.picked`).
   - The same gesture does different things on each tab.
3. **You can't show a song without adding it** (task 5).
   - Nothing in the library puts a song on the output.
   - The volunteer adds it to the run order first, then finds it there.
4. **The "Adicionar" target is remembered but not shown.**
   - The run order's "Adicionar" sets `library_target` to its section (`RunIntent::Add`).
   - The panel then shows every section again as wide buttons.
   - Announcements are missing from that "Adicionar" menu: they come from a different sheet.
5. **A new song takes a detour** (task 8).
   - The path is Músicas ▸ Nova música, which opens an empty "Editar versão" sheet with Título, Artista and Tom first.
   - The lyrics, which are the thing being pasted, come after those fields.
   - Nothing reads the title or the sections from the paste.
6. **Arrangement is a separate sheet.**
   - The arrangement edits the order of sections that live in the lyrics, but in another sheet with its own Salvar / Restaurar.
7. **Text models are buried.**
   - They are reachable only from the Músicas menu, and not from a song or from the run order item that uses them.
8. **F-keys keep working under a panel, but the output is hidden.**
   - Under a panel, `take_commands` still runs, so F1–F6 and the arrows act.
   - The panel covers Programa, so the volunteer acts without seeing the result.
   - Gravar tempos blocks the command keys, which is correct, but nothing shows that they are blocked.
9. **Ctrl+F is silently refused** when a sheet is open (`find_free`).
10. **Settings are seven panels and none shows status.**
    - An OBS disconnect or a pending update is invisible until someone opens that exact panel.
11. **There is no single place for services.**
    - New, previous and types are three sheets.
    - Today's other service (18:00) can only be reached through "Anterior", which isn't where people look for something coming up.

## What changes, flow by flow

```mermaid
flowchart LR
  TB[Menu: Roteiro · Biblioteca · Configurações · Ver] --> PAGES
  RO[Run order · Adicionar in a section] -->|opens on the right tab| BIB
  subgraph PAGES[Pages in the centre column · Esc returns]
    BIB[Biblioteca<br/>Músicas · Slides · Mídia · Anúncios]
    SONG[Música: letra + arranjo + slides]
    NEW[Nova música: colar e conferir]
    LOOK[Aparência da letra]
    RUNS[Roteiros]
    SET[Configurações]
    REC[Gravar tempos]
  end
  BIB -->|Editar| SONG
  BIB -->|+ Nova música| NEW -->|Salvar e adicionar| RO
  BIB -->|Enter: Adicionar em SEÇÃO| RO
  BIB -->|Mostrar agora| OUT[Centre: song outside the run order]
  OUT -->|Adicionar em SEÇÃO| RO
  SONG -->|••• Aparência| LOOK
```

- **One kind of root, one kind of screen.**
  - Four roots, each a menu: Roteiro, Biblioteca, Configurações, Ver.
  - Every screen is a page in the centre with "← Voltar", and Esc always means back [1].
  - The run order, Programa, Próximo and the F-keys never leave view.
- **One library, one selection model.**
  - A click selects and shows the item on the right [4]. Enter, a double click or the blue action adds it [5].
  - Ctrl/Cmd+click picks several items, and the action then says "Adicionar 3 em Louvor".
  - Ctrl+F opens the library page on Músicas from anywhere. While another page is open, it replaces that page instead of being refused.
- **The target is visible and comes from where you clicked** [3].
  - "Adicionar" in a run order section opens the library on the right tab with that section as the target.
  - The run order's "Adicionar" menu gains "Anúncio", which opens the library on Anúncios with Avisos as the target [14].
- **Show a song now, without adding it** [6, 13, 14].
  - "Mostrar agora" opens the song in the centre with a "fora do roteiro" badge, so it can go live like any run order song.
  - "Adicionar em Louvor" in its header keeps it.
  - Back closes it, and it stays in today's history.
- **A new song starts from the paste** [11, 12].
  - Paste the lyrics. The title comes from the first line, sections are found from blank lines and "Refrão:" labels, and repeats link back to the first instance.
  - The slides preview updates as you paste.
  - The main action is "Salvar e adicionar em Louvor".
- **Song editing is one page** [7–10].
  - The page has the lyrics, the arrangement chips and the resulting slides.
  - The version switch sits in the header.
  - Saving is automatic, with Ctrl+Z (decided), and "Pronto" is Esc.
- **Looks are reached from where they are used.**
  - From the song's "•••" ("Aparência da letra…") and from the run order item's menu, as well as from Biblioteca ▸ Aparência.
- **Settings is one page, and it doesn't block** (decided).
  - It opens during a live service like any page; the output keeps running.
  - The list carries a status dot per row [24], so a problem is visible at a glance.
  - A red or amber row also lights a dot on the "Configurações" menu root, so the problem can be seen from the operating surface without opening anything.
- **Services in one place** [22, 23].
  - Upcoming and past are in one list, today's first, and the open one is amber.
  - "Novo roteiro" starts from a template card that shows its sections.
- **Visible blocked keys.**
  - While Gravar tempos holds the keys, the F-key strip dims (*Dimmed never gone*), so it is clear the keys are held.

### Esc, in order

Each Esc does the first of these that applies:

1. Close an open menu or popup.
2. Leave a focused text field (the text is kept).
3. Close the page ("← Voltar").
4. Nothing else.

Esc never touches the output: F3 and the black-screen command do that.

## Scale: research and the proposal

The question was whether a 1080 screen should draw larger.

**What the code does.**
- `window_metrics` computes `clamp(min(w/1280, h/680), 0.75, 1.0)`.
- The design is 1280×680, and the scale never goes above 1.0.
- So a 1920×1080 window draws the 1280 design at 1:1 and spreads the columns wider, which is why the 1080 PNGs look empty.

**What legibility research says.**
- Character height should subtend about **20–22 arc minutes**, with **16–18** acceptable when contrast is good ([Taylor & Francis](https://www.taylorfrancis.com/books/e/9781315098128/chapters/10.1201/b22361-52)).
- Older German workplace rules set 18′ as the minimum ([DIN summary](https://people.freebsd.org/~debdrup/German%20Workplace%20Standards.pdf)).
- People tend to set text smaller than ISO 9241-303 wants, around 14′ ([Springer](https://link.springer.com/10.1111/opo.13170)).

**Patmos's body text (13 px, cap height ≈ 9.4 px) against that:**

| Screen | Distance | Scale 1 | Scale 1.5 |
|---|---|---|---|
| 24″ 1920×1080 desktop (0.277 mm/px) | 65 cm | **13.8′**, too small | **20.7′**, in range |
| 15.6″ 1366×768 laptop (0.252 mm/px) | 50 cm | **16.3′**, acceptable | n/a: the window is already the design size |
| 15.6″ 1080p laptop with Windows at 125 % | 50 cm | about 17′ | n/a: Windows' scale already does it |

Windows picks 125 % or 150 % for many 1080p laptops by itself ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/a/4762034), [HP forum](https://h30434.www3.hp.com/t5/Notebook-Operating-System-and-Recovery/Spectre-X360-13t-Windows-10-scaling-question/td-p/7548192)). That scale reaches egui as points, so those laptops already land near the design size. The case that fails is the 1080 **desktop monitor at 100 %**, and that is the usual booth screen.

**Proposal.**
1. Raise `Metrics::MAX_SCALE` to **1.5**, so the window keeps the same fit (`min(w/1280, h/680)`).
   - A 1920×1080 window then draws exactly the 1280×680 design at 1.5×.
   - The layout, the wireframes and the 1366×768 test all become one picture.
2. Add **Configurações ▸ Esta janela ▸ Tamanho: Automático · 100 % · 125 % · 150 %** [26].
   - Automático is the fit above. The others multiply the fit, for a booth far from the screen.
3. Design every page at **1280×680**. The new wireframes are drawn there; the 1080 render is the same picture at 1.5×.

**The cost.**
- The 1080 reference PNGs of parts 01–03 show the wide layout, which no screen would ever show again.
- Their 680 PNGs become the reference.
- Tickets already built are not affected, because they were built through `Metrics`.
