# 10/01 — One Configurações page with a grouped list

Status: open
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
