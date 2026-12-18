# 10 — Configurações

Wireframe: `wireframes/reference/wire-settings-{pt-br,en}-680.png`, notes rows 24–26, and the
scale research in `wireframes/flows.md` ("The question was whether a 1080 screen should draw
larger"). The owner approved every choice in advance (2026-12-18).

- Every settings topic is one page, "Configurações", with a grouped list on the left:
  TELAS E SOM (Telas, Som) · CONEXÕES (Celular, OBS, Emet, Plugins) · SISTEMA (Atualizações,
  Diagnóstico). Each row shows a short status and a dot: green ok, amber needs a look, red
  broken, grey off. A red or amber row also lights a dot on the "Configurações" menu root.
- Telas: the screens are drawn side by side, the chosen one outlined in blue; "Mostrar teste na
  tela" puts a test pattern on it; "Troca da letra" is a slider with its ms field.
- Esta janela: "Tamanho: Automático · 100 % · 125 % · 150 %". `Metrics::MAX_SCALE` becomes 1.5, so
  Automático draws the 1280×680 design at 1.5× on a 1920×1080 window. A fixed size is a ceiling:
  the window never draws larger than fits.
