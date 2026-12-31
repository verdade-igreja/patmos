# 11 Fundo animado and Emet

Approved by the owner on 2026-12-17. The design screen is `plugins`:
`cargo run -p patmos --features design -- --design plugins`. The draft view is
`crates/patmos/src/app/view/settings_design.rs`, the screen `crates/patmos/src/app/design/plugins.rs`.
Today's pages are the screen `today-panels` and the walk against them is [critique.md](critique.md).

The owner's rules for this part:

- **The backdrop is used mid-service.** The song is live, the background is wrong: open a tile,
  change a colour, use it now. That path is three clicks and has no form in it. The full set of
  controls still exists, one button away.
- **The key names the church.** Emet ties each access key to one church, so Patmos never asks for
  a church, by number or from a list.
- **One action per page.** One blue button: "Usar este culto" on Emet, "Usar agora" on Fundo
  animado.

This part replaces Grok's generic "Plugins" page. The topic keeps its place in the settings menu;
its title is now "Fundo animado" / "Animated background" (`floating-plugins`, changed with this
design).

## References

Each PNG is the whole window with the topic panel open over today's live fixture. Only the panel's
body is binding; the rest is context. `<lang>` is `pt-br` or `en`, `<h>` is `1080` (1920×1080) or
`680` (1280×680). Both frames are binding.

| Reference | State |
| --- | --- |
| `reference/plugins-emet-new-<lang>-<h>.png` | Never connected: empty address, no key |
| `reference/plugins-emet-connecting-<lang>-<h>.png` | "Conectar" pressed, waiting for Emet |
| `reference/plugins-emet-refused-<lang>-<h>.png` | Emet refused the key |
| `reference/plugins-emet-<lang>-<h>.png` | Connected, four services, the next one chosen |
| `reference/plugins-emet-working-<lang>-<h>.png` | "Usar este culto" running: media 2 of 3 |
| `reference/plugins-emet-done-<lang>-<h>.png` | It finished: what it brought |
| `reference/plugins-emet-offline-<lang>-<h>.png` | Connected before, Emet cannot be reached now |
| `reference/plugins-emet-empty-<lang>-<h>.png` | Connected, no services in the coming weeks |
| `reference/plugins-fundo-<lang>-<h>.png` | "Raios de luz" live and selected |
| `reference/plugins-fundo-changed-<lang>-<h>.png` | The same with purple light picked, not used yet |
| `reference/plugins-fundo-off-<lang>-<h>.png` | Nothing live |
| `reference/plugins-fundo-menu-<lang>-<h>.png` | The "…" menu of the third tile |
| `reference/plugins-fundo-favorites-<lang>-<h>.png` | Filter on Favoritos |
| `reference/plugins-fundo-edit-<lang>-<h>.png` | "Todos os ajustes…" on the changed look |

The pictures in the tiles and previews are gradient stand-ins (field colour to light colour); the
app paints the real backdrop there. Names, addresses and dates are invented.

## Numbers

All at scale 1, named at the top of `settings_design.rs`; they move with the view.

| Const | Value | What |
| --- | --- | --- |
| `FORM_W` | 720 | The Emet column's widest; the rest of a wide panel stays empty |
| `SERVICE_H` | `size::ROW` | A service row |
| `SERVICE_ROWS` | 6 | Rows the service list always reserves |
| `STATUS_H` | 22 | The status line |
| `BAR_H` | `size::CONTROL` + 2×`space::MD` | The Emet action row |
| `SUMMARY_H` | 64 | The "Conectado a …" card |
| `CONNECT_W` | 160 | "Conectar", and "Só as letras" |
| `DISCONNECT_W` | 132 | "Desconectar" |
| `WHEN_W` | 180 | A service row's date column |
| `PILL_W`, `PILL_H` | 64, 18 | "próximo", "Ao vivo" |
| `THIN` | 3 | The progress bar; the ring around a chosen swatch |
| `DOT` | 8 | The amber live dot in the Fundo head |
| `FILTER_W` | 736 | The filter row, 8 segments |
| `TILE_COLUMNS` | 4 | Tiles per row; the tile's width follows the grid's |
| `TILE_NAME_H` | 28 | The name row under a tile's 16:9 picture |
| `LIVE_STROKE` | 2 | The live outline, as on Programa |
| `EDIT_W` | 380 | The quick panel, and the editor's right column |
| `SWATCH` | 28 | A colour swatch |
| `OTHER_W` | 72 | "Outra…" after the swatches |
| `END_W` | 56 | The words at a slider's ends |

"Usar este culto" is 200 wide. Gaps: `space::XXL` between the grid and the quick panel and between
the editor's preview and its column; `space::LG` between tiles; `space::XL` before "Usar agora".

## Emet

### Not connected (`emet-new`, `emet-connecting`, `emet-refused`)

From the top, in a `FORM_W` column:

- One sentence: "Ligue o Patmos ao Emet para trazer os cultos, as letras e a mídia."
- **Endereço do Emet**, a text field, help under it: "Quem cuida do Emet sabe o endereço."
- **Chave de acesso**, a password field, help: "No Emet: Perfil > Chaves de acesso. A chave já diz
  qual é a igreja."
- The status line (below), always reserved.
- **Conectar**, blue, `CONNECT_W`. Disabled until both fields have text, and while connecting.

Conectar asks Emet who the key belongs to (`GET /api/patmos/whoami`, Emet ticket AUTH-13 in the
song-library plan): the church's id and name. On success the key goes to the credential store, the
church id and name to the library, and the page turns to Connected. There is no "Token" and no
"Igreja" field any more.

### Connected (`emet`, `-working`, `-done`, `-offline`, `-empty`)

Replaced by [ticket 15-ux/46](../15-ux/tickets/46-emet-services-in-roteiros.md): the services and
their actions are in Roteiros; this page keeps only the connection.

- **Summary card**, `SUMMARY_H`: a CheckCircle icon in `status.good`, "Conectado a <igreja>"
  (strong body), under it "<host> · O Patmos só lê do Emet." (small, soft), and an Outline
  **Desconectar** on the right. Desconectar forgets the key (credential store) and the church, and
  goes back to Not connected. Replacing a key is Desconectar, then Conectar.
  The key is never shown, not even masked.
- **Próximos cultos**, caption heading, then the list. It reserves `SERVICE_ROWS` rows whatever it
  holds, so the bar under it never moves. A row: the name on the left (body), a "próximo" pill on
  the next service, the date on the right in `WHEN_W` ("dom 20 dez · 19:00", local time, short
  weekday and month). The chosen row has `accent.wash` and an accent border; one click chooses.
  The next service is chosen when the page opens. More than six: the list scrolls inside its rows.
  None: "Nenhum culto nas próximas semanas no Emet." in muted body on the first row.
- **The bar**, right under the list: the status line, then a row with the hint "Traz as letras, a
  mídia e o roteiro deste culto." on the left, Outline **Só as letras** and blue **Usar este
  culto** on the right. Both disable while working; "Usar este culto" also with nothing chosen.

**Usar este culto** runs today's three jobs in one: lyrics, media, then the run order (today's
`Colocar no roteiro` rules: missing songs appended, a locked roteiro adds none). **Só as letras**
is today's "Baixar letras".

### The status line

`STATUS_H`, always reserved, small text:

- **Quiet:** muted text, e.g. "Última vez: hoje às 14:02."
- **Working:** the step in soft text ("Baixando a mídia… 2 de 3") and a `THIN` progress bar
  (`surface.control` track, `accent.base` fill) along the line's bottom.
- **Done:** CheckCircle in `status.good`, then what it brought: "Pronto: 6 itens no roteiro, 8
  letras e 3 arquivos de mídia."
- **Failed:** Warning icon in `tones.danger.fill`, then the text in primary. Every failure ends
  with what to do:
  - refused: "O Emet não aceitou esta chave. Peça uma nova a quem cuida do Emet."
  - network: "Sem conexão com o Emet. Confira a internet e tente de novo."
  - malformed: "O Emet respondeu algo que o Patmos não entendeu. Avise quem cuida do Emet."
  - insecure: "O endereço precisa começar com https://."
  - gone: "Esse culto não está mais no Emet. Escolha outro."

## Fundo animado

### The page (`fundo`, `-changed`, `-off`, `-menu`, `-favorites`)

- **Head:** the amber `DOT` and "Ao vivo atrás das letras: <nome>" (strong body), or, with nothing
  live, "Desligado. Clique num fundo para usá-lo atrás das letras." On the right an Outline
  **Desligar**, disabled while off. Under it, small muted: "Um vídeo ou uma imagem do culto tem
  prioridade, e F4 esconde o fundo."
- **Filter row**, `FILTER_W`: Todos, Favoritos, then today's six families (Marinho, Azul, Dourado,
  Verde, Violeta, Neutro). One choice. On the right, Outline **Novo fundo…** with a Plus icon: it
  opens the editor on today's default recipe, nothing live changes.
- **Grid** on the left, `TILE_COLUMNS` per row, every look the filter keeps, scrolling. No pages
  and no "Vazio" slots. A tile:
  - the picture, 16:9, `radius::MD`;
  - live: `LIVE_STROKE` amber (`emphasis`) outline and an "Ao vivo" pill (`black_text` on
    `warm_fill`) in the top-left corner;
  - selected and not live: `LIVE_STROKE` `accent.base` outline;
  - the name row, `TILE_NAME_H`: a star before the name if favourite, the name (body, primary when
    live or selected), a Ghost Dots IconButton on the right.
- **One click on a tile** selects it *and* puts it live (`put_live`). This is the quick path the
  owner asked for: picking a look is using it.
- **The tile menu** ("…" or right-click): Editar… (opens the editor on it), Favorito (check),
  Exportar vídeo…, a separator, Apagar (danger, asks first; the live look cannot be deleted, the
  entry is disabled on it).
- **The quick panel** on the right, `EDIT_W`, about the selected look:
  - a moving preview, 16:9;
  - the name; once a colour differs, "<nome> · <cor>" (the light colour's word, e.g. "roxo");
  - **Cor do fundo**: seven dark swatches and "Outra…"; **Cor da luz**: seven swatches and
    "Outra…". The chosen swatch has a `THIN` ring. "Outra…" asks for a colour (today's hex
    field, in a kit Prompt);
  - **Usar agora**, blue, `Size::Lg`, full width. Disabled when the selected look is already live
    and unchanged;
  - the note under it: changed → "Salva como variação. O original fica como está."; live and
    unchanged → "Este fundo já está ao vivo."; otherwise "A prévia não muda o projetor.";
  - Outline **Todos os ajustes…**: the editor.

A swatch changes only the preview. **Usar agora** saves the changed look as a new entry named
"<nome> · <cor>" next to the original and puts it live; the original is untouched. The same
picture twice is one entry (the book's fingerprint already does this).

**Cor da luz** sets the recipe's first accent and turns the other two by the same hue, so a look's
two-tone character stays. **Cor do fundo** sets the background colour.

### The editor (`fundo-edit`)

The page swaps for the editor; the panel stays.

- Head: a Ghost "Fundos" back button with CaretLeft, then "Todos os ajustes: <nome>".
- Left: a large moving 16:9 preview, caption under it: "Prévia. O projetor mostra a versão de antes
  até você clicar em Usar agora."
- Right column, `EDIT_W`: **Movimento de fundo** (today's scene, a kit Select), **Cor do fundo**
  and **Cor da luz** swatches as in the quick panel, **Brilho** (Escuro … Claro) and **Velocidade**
  (Calma … Rápida) sliders with words at the ends, **Nome**.
- Bottom row: Ghost **Exportar vídeo…** on the left; Secondary **Salvar** and blue **Usar agora**
  on the right. Salvar keeps it without changing the projector.

Every control today's design column has is here; nothing is lost. Controls the recipe has and no
page shows today (vignette, zoom, grain, overlays) stay out of this part. Part 14 puts them in the
editor: [../14-fundo-editor/notes.md](../14-fundo-editor/notes.md).

## Open

- **Live tile pictures:** a tile shows one still frame of its look, rendered once and cached; only
  the quick preview and the editor move. Animating every tile is left out for the church PC's GPU.
- **The swatch palettes** are seven fixed colours each, named in `patmos-backdrop` with their
  words for the variation name. The owner may want different ones after trying it.
- **Emet whoami** does not exist yet. Until Emet ships it, the Emet tickets here wait (or Patmos
  keeps today's church field). See the song-library plan in the Emet repo.

Answered by the owner on 2026-12-17: tiles stay still; the palettes ship as above and may change
after a real service; the Emet page stays as it is until Emet has whoami; a variation is named by
its light colour even when only the field colour changed. Fundo animado (tickets 01, 05 to 08)
is built.
