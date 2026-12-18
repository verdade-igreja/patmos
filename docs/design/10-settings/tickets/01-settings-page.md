# 10/01 — One Configurações page with a grouped list

Status: done
Design: ../../wireframes/reference/wire-settings-{pt-br,en}-680.png, ../notes.md,
../../06-libraries/reference/library-songs-pt-br-1080.png (the calm list look to match),
docs/ui-guidelines.md §8.

Today each settings topic (`Topic::Phone | Obs | Sound | Output | Diagnostics | Updates | Plugins
| Emet`) is its own centre page ("Voltar · Tela de saída") with no way to move between them but
the top menu. `view/settings.rs` draws the bodies (`settings::body`, `Page`).

## What

1. Any settings topic opens one page titled "Configurações" / "Settings". Its left column
   (about 216 design points, `space`-based padding, no box around it) is a grouped list:
   - TELAS E SOM: Telas (Output), Som (Sound)
   - CONEXÕES: Celular (Phone), OBS, Emet, Plugins (today's "Fundo animado" label stays if that
     is the topic's current name)
   - SISTEMA: Atualizações (Updates), Diagnóstico (Diagnostics)
   Group captions use `patmos_kit::section_header` (small caps). Each row: the name on the
   left, then right-aligned a small soft status word and a dot. The chosen row has the
   library's soft selected fill with the 1 px accent outline. Clicking a row opens that topic
   (same intent as the menu entry). Rows have fixed rects (Still rule).
2. Status words and dots come from what the app already knows (the top bar's `Marks` /
   `settings_labels`, `phone_status`, OBS `tone`, updates problem/new version, the plugin
   count, Emet connection): Telas "Projetor"/the output screen name, green; Som the device
   name, green; Celular "ligado, N vistos" green or "desligado" grey; OBS "conectado" green /
   "sem conexão" red / off grey; Emet "conectado" green / "desconectado" grey; Plugins count,
   grey; Atualizações "nova versão" amber / "em dia" grey; Diagnóstico grey. Use the theme's
   success / warning / danger / muted tokens (no literal colours). Where a status is not known
   from the data the view gets, show only the grey dot — do not add new background work.
3. The right side is today's body of the chosen topic, unchanged except that it now lives to
   the right of the list.
4. The "Configurações" menu root in the top bar gets a small dot (amber or red, the worst row)
   when any row is amber or red (`root_dots` exists for this). Its menu entries still open the
   page on that row.

## Done when

- Tests: each row opens its topic; the chosen row follows the topic; rects equal for every
  chosen row and every status (Still rule); the root dot appears only for an amber/red row.
- `today-panels` screenshots of the settings states (`output`, `sound`, `phone`, `obs`,
  `updates`, `diagnostics`, `plugins`, `emet`) show the list; copy `today-panels-output-*` and
  `today-panels-obs-*` into `../reference/`.
- `scripts/check.sh` and clippy 1.100 pass.

## Notes from implementation

- The shell still draws the current top bar (Roteiro, Biblioteca, Configurações, Ver), the Fundos strip and the F-keys in the bottom bar. The wireframe shows the older bar, with the F-keys in that bar. Same as the Anúncios ticket.
- There is no vertical rule between the list and the body. The library list has none. The wireframe draws one.
- The list is 280 design points, not 216. At 216, "Fundo animado" and "Animated background" were cut off beside the status word. The status column stays a fixed 108 points.
- Celular off is "desligado" in grey. The wireframe draws "não pareado" in red.
- Emet is a row. The wireframe leaves it out.
- The right side is today's body of the open topic. Drawn screens, the test pattern, the lyric slider and Tamanho are ticket 02, which replaces these reference PNGs.
- Plugins keeps "Fundo animado" / "Animated background". The count is the looks in the book (9 in the fixture). The wireframe says "Plugins" and "2".
- Som shows the chosen device ("Mesa de som" / "Sound desk"). The wireframe says "USB".
- OBS down is "sem conexão" / "not connected", the menu's words. The English wireframe says "offline".
- The menu entries keep today's names ("Tela de saída"). The list row is "Telas".
- The Configurações root carries one dot, the worst of amber and red, inside the button. A green or grey list leaves it plain. On the output fixture OBS is red, so the root is red.
- Diagnóstico is a grey dot with no word. OBS switched off is the same. A failed update check is an amber dot with no word. Telas with no screen known is a grey dot with no word.
- The numbered badges on the wireframe are critique marks, not controls.
