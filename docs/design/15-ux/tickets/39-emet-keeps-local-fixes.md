# 39 Emet must not erase lyrics fixed in Patmos

Status: built
Priority: P1
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

Someone fixes a word in Patmos during a service. When Emet later sends a newer version of that song, "Usar este culto" or "Só as letras" replaces the lyrics without a word (`should_replace` and `store_one`, `src/emet/mod.rs`). The check never looks at whether the song was changed here, although songs carry a "não enviado" mark. The report only says "1 atualizada".

## What

Decided by the owner, 2026-12-27: when both sides changed, the Patmos text wins.

- The Patmos text stays in use. Emet's text comes in as a second version named "Emet", and the report lists the song: "2 letras mudaram nos dois lados", with their names. Comparing the two is ticket 70.

"Changed here" counts the arrangement as well as the text. Today "não enviado" is set only when the text was touched, and `store_one` replaces the whole song, so an arrangement made here would still be lost.

No text is lost. A song not changed here updates as today.

## Done when

- Tests: text and arrangement, each changed only here, only there, both, neither, with and without Emet's date stamp.
- A song that is live is not rebuilt by a download while it is on the wall, unless its own text changed.
- `scripts/check.sh` passes.

## Notes from implementation

The last Emet send is stored on the song as the extra header `emet_sent` (a fingerprint of title, artist, lyrics and arrangement). That lives in the song file, the same place as `emet_updated`, so the library schema did not need a migration.

A song is changed here when that fingerprint no longer matches the stored song. Songs from before this change have no `emet_sent`. They count as changed here only with evidence: the "não enviado" mark, or an arrangement that is neither the one Emet's incoming text gives nor every section once in order. An old song whose text was edited without "não enviado" and whose arrangement still matches Emet's text is treated as not changed here, and a newer Emet lyric replaces it, as today.

When both sides changed, Original keeps the Patmos text and arrangement, Emet's text is stored as a version named "Emet" (updated in place while nobody edited it; an edited one is kept and the new text gets "Emet 2"), and the Emet report lists the titles: "2 letras mudaram nos dois lados: …". A song changed only here is left alone. A song changed only there still updates as today.

A live song is rebuilt only when its Original text was replaced. Keeping the Patmos text, or a download that does not change that song, leaves the wall and an open slide draft as they are.

Checked by test: text and arrangement, each changed only here, only there, both, neither, with and without Emet's date stamp; an old song with no sent mark; a live song not rebuilt unless its own text changed; the report line with two names.

Not checked: a real Emet server, a projector, Windows, Mac.
