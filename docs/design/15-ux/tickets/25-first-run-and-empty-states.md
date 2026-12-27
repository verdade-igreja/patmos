# 25 The first five minutes

Status: built
Priority: P1
Size: M
Blocked by: 05, 21
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-start-*.png`

## Problem

A new install opens on "Nada aberto · Clique em um item do roteiro", with no items to click. Nothing says what to do first. Empty areas state a fact without a way out: "Nenhuma imagem nesta playlist." has no button beside it. "Nenhum item no roteiro." is the same.

## What

- With an empty library and run order, the centre shows three steps, each with one button and a tick when done: **1 Tela da igreja** (the screen found, and the test picture), **2 Músicas** (colar uma letra, or importar uma pasta), **3 Primeiro roteiro**. It goes away by itself when the third is done, or with "Pular".
- Emet, when set up, does steps 2 and 3 at once: a quiet link under them.
- Every empty state gets one action: Fundos "Importar…", the run order "Adicionar música", Slides "Novo deck", a search with no result "Criar "<texto>"" on Músicas.

## Done when

- A test walks from an empty data folder to a slide on the wall using only what the screen offers.
- An existing library never sees the steps.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

- The steps are `view/start.rs`, drawn in the centre while nothing is open. `app/start.rs` decides when: once, on the first start, only a library with no song and a run order with no item is new. The key `ui_start` keeps the answer, so an existing library never sees them and they never come back.
- "Mostrar teste" turns the projection on when it is off, uses a screen that was only offered until then (05), and becomes "Sim, apareceu". The test picture leaves the wall when the steps leave the screen.
- With no projector the step says to connect it, and the blue step is Músicas: a volunteer at home is not stuck. "Montar o roteiro" waits for the first song.
- "Importar…" in an empty playlist of Fundos adds the files to that playlist, not to the run order.
- "Criar "<texto>"" opens Nova música with the text as the title line.
- `an_empty_install_reaches_a_slide_on_the_wall_with_what_the_screen_offers` clicks only texts that are painted.

Differences from the reference:

- Step 2 can be used from the start; the reference had it dimmed until step 1 was done.
- The Emet line is a plain quiet button, not blue: blue is the one action. "Pular" and the second buttons are the small size.
- The run order keeps its dashed "Adicionar" under "Adicionar música", for media, slides and sections.
- Slides, Anúncios and an empty Músicas have no new button: their "+ Novo…" rows are right under the text.
- On a tall window Fundos stays open, as on every start; the reference had it folded.
