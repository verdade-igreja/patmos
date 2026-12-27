# 90 Ctrl/Cmd+K does it now: a fundo on the screen, a setting open

Status: built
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

- A fundo is a file of any Fundos collection, or a fundo animado. A picture or a video that is in none (a photo of the notices, a testimony video) opens in the library as before: it must not become the background by one Enter.
- Enter goes through the same code as the click on the tile, so it follows the tile's rules: a song with a fundo of its own gets the new one as its own; with nothing on the projection the fundo is shown alone; "Esconder tudo" and "Tirar fundo" are lifted; "Congelar" stays.
- "Desfazer" is in the notice, and Ctrl/Cmd+Z does the same while the notice is up. Later Ctrl/Cmd+Z leaves the projection alone. It puts the old fundo back and keeps what is on air: a song that went on stays on its slide. What the fundo took off (a video, a deck, nothing) comes back, and what it lifted is hidden again.
- **With nothing typed, a fundo opened lately opens and is not used.** Otherwise Ctrl/Cmd+K and one stray Enter would change the projection.
- "Usar agora" is always amber, not only with something on the projection: with nothing there, it puts the fundo there too.
- Settings: 26, in one table (`SETTINGS`), each with everyday words in both languages (`find-words-…`). The setting is scrolled into sight and outlined for 2.5 seconds. One that its page hides now marks what brings it (a new code marks the switch of the remote). Patmos has no microphone setting: "microfone" finds the sound output.
- A song found by a line: in the roteiro, it opens with the slide search on that line and the slide marked; elsewhere the library's preview opens with that slide outlined. No slide is chosen.
- The sheet is 688 wide (was 560), for the fourth button.
- Not tried by hand on Windows or a Mac.
- Release build, 5,000 songs and 2,000 files: a letter in the search 7.0 ms, opening it 3.7 ms.
