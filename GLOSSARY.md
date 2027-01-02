# Patmos

Presentation software for live events: the operator shows songs, slides and media on a projector
while the event happens.

## Events

**Event**:
One occasion being presented, such as a Sunday gathering or a conference session.
_Avoid_: Service, culto, show

**Roteiro** (run order; `Event` in code):
The ordered list of items presented during one event.
_Avoid_: Setlist, service list

**Seção fixa** (fixed section; `FixedSection` in code):
A section of the run order that is in every roteiro, such as the welcome loop. Its name, items,
their order and its autoplay are the same in all of them; its place is each roteiro's own, and
what is on air is only the open one's. It is a section of a roteiro, not a song's **Seção**.
_Avoid_: Global section, pinned section

**Culto do Emet** (Emet service; `Service` in code):
An event as Emet holds it, with its songs and media. Roteiros shows the coming ones under "Do Emet";
a roteiro remembers which one it was made from, so "Atualizar" can bring what Emet added since.
_Avoid_: using "culto" for an event made in Patmos

**Modelo de roteiro** (run template; `RunTemplate` in code):
A saved set of section names that a new roteiro starts from, so they are not typed again each time.
_Avoid_: Event template, template

**Anúncio** (announcement; `Announcement` in code):
A text from the library, such as a notice for the congregation, that the operator puts in the
Anúncios section of a roteiro and shows on the output. F6 takes it off the screen.
_Avoid_: Notice, aviso

**Search of everything** (Ctrl/Cmd+K; `find_any` in code):
The sheet that finds songs, decks, files, announcements, items of the open roteiro, other roteiros and pages from any screen. The library's own search ("Tudo" and its tabs) looks only in the library.
_Avoid_: command palette, spotlight

**Item**:
One entry in a run order, such as a song, a slide deck or a video.
_Avoid_: Cue, element

**Operator**:
The person running Patmos during an event.
_Avoid_: User, presenter

**Output**:
What the audience sees on the projector or screen.
_Avoid_: Stage, live screen

**Remote**:
A phone or tablet on the local network that controls the output, so someone else, such as a band
member, can choose a song and move through its slides.
_Avoid_: Controller, companion app

**Programa**:
The picture in the operator's window of what the output shows now. It sits in the right panel,
floats in a mini window, or goes under the run order.
_Avoid_: Live monitor, live view

**Preview**:
A small monitor in the operator's window that shows a slide without putting it on the output.
_Avoid_: Program, stage preview

**Preview mode**:
An operator setting in which a click shows a slide on the preview and a double click puts it on
the output. With it off, a single click puts a slide on the output.
_Avoid_: Rehearsal mode, safe mode

**Background**:
The image or video shown behind the text of a slide on the output. It lasts only while Patmos is
open: no choice of background, a modelo's included, is there the next time.
_Avoid_: Backdrop (that is the name of a separate project), wallpaper

**Background override**:
One image or video the operator chooses as the background for every item, until they pick another
or clear it. It does not change the item, the event or the template.
_Avoid_: Default background, theme

**Biblioteca** (library):
The one page with everything kept: letras, images, videos, fundos animados, slides and
announcements. The strip of **Fundos** under the slides is the short way to backgrounds; its expand
button opens the library on what can be one.
_Avoid_: Acervo, mídia (that is one tab of it), the expanded Fundos

**Coleção** (collection; `Playlist` in code):
A named list of images or videos in the media library, from which the operator picks backgrounds.
It is not a run order.
_Avoid_: Playlist, run order, roteiro, setlist

**Aparência da letra** (text look; `Template` in code):
A named look for slides: font, size, colours, outline, shadow, text position, lines per slide and
a default background. An event has a default template, and any item can use another.
_Avoid_: Modelo de letra, modelo, lyric template, theme, style, design system

## Songs

**Song**:
A piece of music with its lyrics, divided into sections.
_Avoid_: Music, hymn, louvor

**Seção** (section; `Section` in code):
A named part of a song whose text exists only once, such as a verse, chorus or bridge.
_Avoid_: Part, block, stanza

**Versão** (song version; `SongVersion` in code):
A named version of a song's text and slide rule. Every song has at least one; the first is its
main version.
_Avoid_: Edition, variant

**Slide**:
The text shown on the output at one time. A section holds one or more slides.
_Avoid_: Page, screen, frame

**Deck**:
A run-order item that shows a sequence of images, such as the announcements, one at a time. A PDF
becomes one, an image per page.
_Avoid_: Slideshow, presentation, slides

**Deck image**:
One image of a deck as shown on the output. Unlike a slide it has no text or template.
_Avoid_: Slide, page

**Slide break**:
A point where a section's text moves to the next slide. Patmos places them automatically unless
someone tags them to follow the pacing of the music.
_Avoid_: Split, page break

**Arrangement**:
The order in which a song's sections are sung, where a section may appear more than once. Unless
someone changes it, it is the sections in the order they were written.
_Avoid_: Flow, sequence, roadmap

**Instrumental**:
A step in an arrangement where the band plays without singing, so the output shows only the
background.
_Avoid_: Interlude, solo, gap

**Detour**:
A jump during an event to a section that does not come later in the arrangement. "Next" then
returns to the point where the arrangement was left.
_Avoid_: Ad lib, skip

**Timing**:
How long each slide of a song stays on the output before the next one, captured in a recording
session. A slide's timing applies everywhere that slide repeats in the arrangement.
_Avoid_: Cue times, sync, karaoke

**Recording session**:
A rehearsal where someone plays a song and presses a key at each slide change, so Patmos captures
the song's timing.
_Avoid_: Rehearsal mode, training

**Auto mode**:
Patmos moves to the next slide by itself, following the song's timing from the slide currently
shown. The operator can stop and restart it at any moment.
_Avoid_: Autoplay, auto-advance, karaoke mode

**Live edit**:
A correction to a song's text made by the operator during an event, kept and synchronised later.
_Avoid_: Hotfix, quick edit

**Cópia de segurança** (backup; `backup` in code):
One file with the library's database and media, without access keys or paired phones, that
Configurações writes and restores.
_Avoid_: Export, sync

## Interface

**Encaixe**:
The saved way one media file meets the output frame. The four words are Preencher (fill), Ajustar
(fit), Esticar (stretch) and Original. One value is stored on the file and used wherever that
file is shown.
_Avoid_: fit mode, crop, scale

**Preto** (black; F3 or B):
Nothing is drawn on the output, while the operator keeps working on the screen.
_Avoid_: Esconder tudo, Hide all

**No ar** (on air):
On the output now. The action is **Pôr no ar** (put on air).
_Avoid_: Ao vivo, AO VIVO, publicar, mostrar agora, live

**Excluir** (delete):
Gone from the library.
_Avoid_: Apagar

**Tirar** (take out):
Out of the run order or off the screen. The thing stays in the library.
_Avoid_: Remover, apagar

**Congelar** (freeze; F5):
Holds the picture on the output while the operator keeps working on the screen. Only the picture
freezes: a live video keeps its sound.
_Avoid_: Pause, stop

**Limpar tudo** (clear all; F8):
Takes the item, the background and the announcements off the output. "Desfazer" puts them back.
_Avoid_: Encerrar, End, Esconder tudo

**Painel flutuante** (floating panel):
A panel opened from the Configurações menu or another menu, over the operator window, such as the
Celular or Som panel. Keys are off while one is open, and Esc closes the top one.
_Avoid_: Popup, dialog

**Plugin**:
A feature added to Patmos later. It is loaded inside Patmos, not built yet.
_Avoid_: Extension, add-on
