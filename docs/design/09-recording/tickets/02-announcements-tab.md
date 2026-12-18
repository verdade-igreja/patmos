# 09/02 — Anúncios, the fourth Biblioteca tab

Status: done
Design: ../../wireframes/reference/wire-library-announcements-{pt-br,en}-680.png,
../../wireframes/notes.md rows 2, 5, 18, 19, ../../wireframes/critique.md "Anúncios",
../../06-libraries/reference/library-*-pt-br-1080.png (the calm library look to match),
docs/ui-guidelines.md §8 "Calm look". The owner approved the wireframe in advance.

Today Anúncios is a big floating sheet (`Sheet::Announcements`, `view/announcements.rs`,
`app/announce.rs`) with a 590 px text box and four coloured buttons in its foot
(Excluir red, Salvar, Adicionar yellow, Publicar green, Parar / Parar todos red). The owner finds
it ugly and hard. It becomes the fourth tab of the Biblioteca page, drawn like the other tabs.

## What

1. **A fourth tab.** The Biblioteca tab bar (`view/library.rs`, `TABS`) reads
   Músicas · Slides · Mídia · Anúncios (en: Songs · Slides · Media · Announcements), same
   underline-tab look. Choosing it shows the announcements body inside the library page, under
   the same header ("Voltar", "Biblioteca", the "Adicionando em SEÇÃO" target menu). Everything
   that opened the sheet (`Intent::OpenSheet(Sheet::Announcements)`, the top bar's
   Biblioteca → Anúncios entry, the macOS menu, any key) now opens the Biblioteca on the
   Anúncios tab. The old floating sheet is no longer reachable; delete what becomes dead code
   (keep `Sheet` variants only if something else still needs them).
2. **Body: list left, editor right** (wireframe), split like the Músicas tab:
   - **List.** One row per announcement: the name (body text) and under it, small and soft,
     "where · how · how long", e.g. "embaixo · fixo · 30 s", "no meio · fixo" (until stopped),
     "embaixo · rolando". The chosen row uses the library's soft selected fill with the 1 px
     accent outline, as in Músicas. An announcement that is on air carries a small amber
     "NO AR" / "ON AIR" pill at the right of its row (`theme.emphasis`). Under the list a dashed
     "+ Novo anúncio" (same dashed button as "+ Nova música"), which creates one and chooses it.
   - **Editor.** A 16:9 **preview** of the output, labelled "Prévia" in its top-left corner,
     showing the text where it will appear (top / middle / bottom band, a dark band behind
     white text). It does not need to animate "Rolando". Under it: "Nome" (one-line field),
     "Texto" (ONE-line field, not a big box), then three joined pick-one controls
     (`patmos_kit::choice_grid` / `segmented`, the joined well): Em cima · No meio · Embaixo
     across the full width; then on one row Fixo · Rolando and 10 s · 30 s · 60 s · ∞.
     A stored duration that is not 10, 30 or 60 shows no cell chosen; drop the free number
     field (`SecsField`, `SecsText`, `SecsCommit`).
3. **No Publicar, no Parar, no Salvar on this page** (critique: one way to go on air — the run
   order publishes, F6 clears). Remove Publish, Stop, StopAll and the Save button.
   **Changes write by themselves**: a pick-one choice writes at once; the name and text write
   when the field loses focus, on Enter, when another announcement or tab is chosen, and on
   leaving the page (reuse how the code already saves a draft before Add). An empty draft that
   cannot be written stays a draft as today.
   Excluir moves into the page header's "•••" menu while the Anúncios tab is open (with the
   existing delete question).
4. **Foot**: the muted hint "Vai ao ar pelo roteiro. F6 tira todos." / "Goes on air from the run
   order. F6 clears them all." on the left, and on the right the blue primary
   "Adicionar em <Seção>" with an "Enter" key cap, like the Músicas tab's main action (it is
   today's Add; off while the run order is locked or nothing is chosen). Enter does it.
5. **Still rule**: no control's rectangle depends on the choice, the on-air state or the text.
6. **Design fixture**: the `today-panels` state `announcements`
   (`crates/patmos/src/app/design/today_panels.rs`) shows the library page on the Anúncios tab
   with the five invented announcements; make "Berçário no salão 2" on air so the pill shows.

Use only `patmos_kit` widgets and theme tokens; no stock egui widgets, no literal colours, no
`px(<literal>)` in view files (named constants are fine) — `app/guards.rs` checks this.
All strings in both `crates/patmos/i18n/pt-BR.ftl` and `en.ftl`; remove strings that become unused.

## Done when

- Tests: clicking each control gives its intent; the four tabs; Enter adds; the on-air pill is
  drawn only for an on-air row; rects equal with and without a choice / on air (Still rule);
  the old sheet entry points open the Anúncios tab. Update or delete the old sheet's tests.
- `scripts/view-screenshots.sh today-panels <dir>` makes `today-panels-announcements-{pt-br,en}-1080.png`
  that match the wireframe's layout; copy them into `../reference/`.
- `scripts/check.sh` passes, and `cargo +1.100 clippy --workspace --all-targets --all-features -- -D warnings`.

## Notes from implementation

- The shell still draws the current top bar (Roteiro, Biblioteca, Configurações, Ver) and the Fundos strip. The wireframe shows the older bar, with the F-keys in that bar. Same as ticket 01.
- The Programa column is the live shell: an empty output and "Fundos: Orar". The wireframe draws the lyric preview and the next slide there.
- There is no vertical rule between the list and the editor. Neighbouring regions differ by surface, and Músicas has none. The wireframe draws one.
- The primary button's key cap is "↵". The kit cap only fits a short key; the wireframe writes "Enter".
- The editor includes Nome. The ticket asks for it; the wireframe image shows only Texto.
- The English tab is "Announcements". The wireframe says "Notices".
- The preview is a flat panel with a dark band and the text in that band. The wireframe draws a diagonal placeholder. Rolando is not animated. On a wide window the picture keeps the column width and stops at 200 pt, as the wireframe does, so it is 16:9 only while that height fits.
- The English motion control is "Scroll", and the row subtitle says "scrolling".
- The foot hint is the ticket's sentence. The English wireframe shortens it to "F6 clears all."
- The red numbered badges on the wireframe are critique marks, not controls.
- Excluir is in the header "•••" and asks before it deletes. The page has no red delete button.
