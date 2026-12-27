# 90 Ctrl/Cmd+K does it now: a fundo on the screen, a setting open

Status: open
Priority: P1
Size: M
Blocked by: 79
Design: the sheet of 79 (`../reference/ux-search-global-*.png`); only words and rows change

## Problem

Asked for by the owner, 2026-12-27: "cmd+k should search anything (lyrics, fundos, anything) so it take quick effect either opening a config window or setting a fundo right now."

79 finds songs by title, artist and lyrics, decks, files, announcements, roteiros and pages. It does not find the fundos animados, nor a single setting, and Enter on a picture only shows it in the library: to use it as the background there are two more clicks.

This changes one rule of 79 ("Enter never changes the output"): a fundo is applied at once, because that is what it was searched for. Songs, decks and videos of the roteiro still open and never go on air from here.

## What

- **Fundos**: every picture, video and fundo animado is found by its name, and by its colour ("azul"), as in the Fundos panel. Enter uses it now, exactly as a click on its tile does, so it goes on the projection when something is on it. The sheet closes, and the notice says which fundo it is, with "Desfazer".
- **Settings**: each setting is found by its name and by the words people use for it ("volume", "atraso", "projetor", "microfone", "senha"), and Enter opens its page with that setting in sight and marked for a moment.
- **Lyrics**: a song found by a line opens on the slide of that line.
- The foot says what Enter does to the row chosen: "Abrir", "Usar agora" on a fundo. "Usar agora" is amber while something is on the projection, as everything that changes it.
- Ctrl/Cmd+Enter still adds to the roteiro what can be added; Shift+Enter shows a file in the library.
- What only hides, freezes or ends the projection is still not listed: those have their F keys, and one wrong Enter would black the screen.

## Done when

- Tests: a fundo of each kind is found by name and by colour and Enter applies it, with a song on air, with nothing on air and with "Congelar" on; "Desfazer" brings the old one back; Enter on a song, a deck, an announcement or a roteiro still changes nothing on the output; every row of every settings page is found by its own name in both languages; a line of the lyrics opens on its slide.
- Measured in release as in 79: a key press answers within one frame.
- Look: `scripts/view-screenshots.sh` PNGs compared with the reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
