# 08 — Aparência da letra

Wireframe: `wireframes/reference/wire-text-look-{pt-br,en}-680.png`. The owner approved every choice
below in advance (2026-12-18).

- The text models are a page in the centre (`Page::TextLook`), opened from Músicas → Modelos. The
  old wide sheet is gone.
- Model chips across the top, a dashed "+ Novo" that writes a copy at once, and "usado por N
  músicas" after the chosen name.
- The preview takes 55% of the width, with Verso curto / Verso longo under it.
- The inspector is an accordion: one group open, the others show a summary ("branco · amarelo",
  "4%", "embaixo · 5%"). Contorno holds the shadow too.
- Writing: autosave 0.8 s after the last change while the pointer is up; Ctrl+S writes now;
  Ctrl+Z undoes and writes. Leaving or choosing another model writes; a draft that cannot be
  written asks (Discard) and opens the group that holds the problem.
- The foot shows the status and "Pronto [Esc]"; "•••" holds Duplicar and Excluir. Padrão is locked.
