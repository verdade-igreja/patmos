# 11 Plugins: Fundo gerado and Emet, critique of today's pages

Written 2026-12-17 for local ticket 39, before the design session. It walks Configurações ▸
Plugins (the generated background, "Fundo gerado") and Configurações ▸ Emet against
[principles.md](../principles.md) and [ui-guidelines.md](../../ui-guidelines.md) §8, as a
volunteer who has never opened them.

The screen is `today-panels`: `scripts/view-screenshots.sh today-panels` saves
`target/design/today-panels/today-panels-<state>-<lang>-1080.png`. The states this part adds:

1. `plugins`: Fundo gerado on, family Dourado, recipe "Raios de luz" chosen and live.
2. `plugins-off`: the same with Fundo gerado off.
3. `emet-new`: nothing filled in yet.
4. `emet`: filled in, lyrics downloaded, four services, the first chosen.
5. `emet-busy`: a download running.
6. `emet-refused`: Emet refused the token.

The address, the services and the counts are invented. The design screen does not paint the
background preview: the black box is the preview's rectangle.

## Emet

### Five minutes: the page asks for things a volunteer cannot know

- **Place:** `emet-new`.
- **Today:** three empty fields: Endereço, Token, Igreja. "Token" is jargon. "Igreja" wants a
  number (the church id); nothing says where to find it. A volunteer stops here.
- **Smallest change:** this page is filled in once, by whoever installs Patmos. Split it:
  - *Not connected:* one sentence ("Liga o Patmos aos cultos e letras do Emet."), the address,
    a "Chave de acesso" field with where to get it ("No Emet: Perfil ▸ Chaves"), and one blue
    "Conectar". The church is picked from a list after connecting, not typed as a number.
  - *Connected:* "Conectado a emet.… · Igreja Central" with a quiet "Desconectar". No token
    field at all: it lives in the credential store and is never shown or asked for again.

### Never shown: the token field shows its length

- **Place:** `emet`, `emet-busy`, `emet-refused`.
- **Today:** a masked field with 15 dots, editable on the shared PC. It hints at the secret's
  length and invites a volunteer to clear it.
- **Smallest change:** the connected state above. Replacing the key is "Desconectar", then
  connect again.

### Still rule: the buttons appear and vanish

- **Place:** `emet` against `emet-busy` and `emet-new`.
- **Today:** "Baixar mídia" and "Colocar no roteiro" exist only while a service is chosen, and
  all three buttons vanish while downloading, so the list of services jumps up 76 px and back.
  The status line also comes and goes.
- **Smallest change:** fixed slots. Buttons stay and disable; "Baixando…" replaces the status
  text in a line that is always there.

### One action: three equal buttons, and an order nobody explains

- **Place:** `emet`.
- **Today:** "Baixar letras", "Baixar mídia", "Colocar no roteiro" are three full-width grey
  buttons above the list they act on. The service is chosen *below* the buttons. Whether
  "Colocar no roteiro" also brings lyrics and media is not said.
- **Smallest change:** list first, actions after. One blue "Usar este culto" that brings the
  lyrics, the media and the run order in one go, with its progress in the status line. Getting
  only the lyrics stays as a quiet link for the library.

### Every failure says what to do: half of them do

- **Place:** `emet-refused`; strings `emet-network`, `emet-malformed`, `emet-empty`.
- **Today:** "O Emet recusou o acesso. Confira o token e a igreja." names the fix but in
  jargon. "Não foi possível falar com o Emet." and "O Emet respondeu algo que o Patmos não
  entendeu." say nothing to do. All are plain muted text, the same as the success line.
- **Smallest change:** each failure ends with a step ("Confira a internet e tente de novo.",
  "Avise quem cuida do Emet."), and failures use the danger tone with an icon; success stays
  quiet.

### Glance: the service list is centred text in buttons

- **Place:** `emet`.
- **Today:** "Culto da noite · 2026-12-20 19:00" centred in a full-width button. The date is
  ISO; two services on the same day read alike.
- **Smallest change:** rows like the run order's: name left in Body, "dom 20 dez · 19:00" right
  in muted, today's or the next service marked "próximo".

### Truth: "O Patmos só lê. Nada é enviado ao Emet."

- **Place:** under Endereço.
- **Today:** true now. ADR 0004 (amended 2026-12-17) lets Patmos send a fixed lyric back later.
- **Smallest change:** keep the line until that write is built; the design leaves room for a
  second line then. Under Endereço it reads as help for the address; it belongs in the
  connected summary.

## Fundo gerado (Plugins)

### Five minutes: the page title and the switch say different things

- **Place:** `plugins`.
- **Today:** the page is "Plugins" (jargon), the switch "Fundo gerado", the help talks about F4.
  Below there is a "Biblioteca", a design column, and three buttons. A volunteer sees about
  thirty controls for "make the background nice".
- **Smallest change:** call the page "Fundo animado". Two levels: *choose* (a grid of
  ready backgrounds with live thumbnails, one click puts it live) and *edit* (the current
  column), behind "Editar…" on a chosen tile.

### Recognition: names instead of pictures

- **Place:** `plugins`, the library column.
- **Today:** families are six word buttons, recipes are a list of names, empty slots read
  "Vazio" twice. The only picture is the 96 px preview on the other side.
- **Smallest change:** recipe tiles with their own small moving preview, families as a filter
  row of colour chips with names, no "Vazio" slots (the page holds as many tiles as exist).

### Visible modes: two ways to go live

- **Place:** `plugins` against `plugins-off`.
- **Today:** the "Fundo gerado" switch turns the feature on; the green "Ao vivo" button puts
  the chosen recipe live; the note under the library says which is live. With the switch off,
  "Ao vivo" still looks ready.
- **Smallest change:** one state. The live tile has the amber outline and "Ao vivo"; clicking
  another tile makes it live; "Desligar" turns the generated background off. No separate
  switch.

### Calm look: green buttons, blue toggles, three meanings of one name

- **Place:** `plugins`.
- **Today:** "Salvar" and "Ao vivo" are green, a colour §8 keeps for nothing here. "Favorito"
  is a blue-outlined button that is really a toggle. "Raios de luz" is at once the recipe, the
  scene above the preview and the text in Nome.
- **Smallest change:** "Ao vivo" goes (above); "Salvar" is the blue action of the editor;
  Favorito is a star icon on the tile; the scene is a picker labelled "Cena", the name a field.

### No jargon: hex colours and "Ciclo"

- **Place:** `plugins`, design column.
- **Today:** Fundo `#05081a` and Destaque `#3b6cff` are text fields. "Ciclo · 18 s" means the
  loop length.
- **Smallest change:** colour swatches (the theme's palette plus "Outra…"), and "Velocidade"
  as a slider from Calma to Rápida.

### Every failure says what to do: export

- **Place:** strings `plugins-export-failed`, `plugins-export-no-ffmpeg`.
- **Today:** "A exportação falhou." and "Instale o ffmpeg…" (a volunteer cannot install
  ffmpeg on the church PC).
- **Smallest change:** export lives in the editor only; the ffmpeg case says "Peça a quem cuida
  do computador para instalar o ffmpeg." and the failure says where the log is.

## Out of scope

- The floating sheet frame and its red "Fechar": part 01 decided the frame; part 10 moves all
  settings into one Configurações page.
- Where the Emet page sits in Configurações (Conexões group): part 10.

## Open for the owner

1. **Emet "Usar este culto"** in one step (lyrics, media and run order together): yes?
2. **Church picker** after connecting needs `GET /api/me` or a churches list from Emet: check
   the token can read it, or keep the number for now.
3. **Fundo animado** as tiles that go live on one click, with editing behind "Editar…": yes?
