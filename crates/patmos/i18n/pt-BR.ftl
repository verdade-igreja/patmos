# Patmos operator window, Brazilian Portuguese.
# Wording matches the strings the window showed before catalogs existed.
# Ids match en.ftl.

app-title = Patmos
output-title = Patmos — Saída

size-pixels = { $width }×{ $height }

step-heading = { $n }. { $name }
instrumental = Instrumental
section-default-name = Seção { $n }

live = No ar · { $size }
nothing-live = Nada no ar
previous = ← Anterior
next = Próximo →
black = Preto (B)
auto = Auto
slide-duration = { $seconds } s
song-graph = Grafo da música

badge-black = Preto
badge-clear-text = Sem texto
badge-clear-background = Sem fundo
list-joiner = {" · "}

background-too-large = A imagem de fundo { $path } é grande demais ({ $width }×{ $height }). Use uma com até 8192 px de lado.
background-error = Não foi possível abrir a imagem de fundo { $path }. Escolha outra em Fundos.

startup-locked = Patmos já está aberto
startup-no-data-dir = Não foi possível achar a pasta da biblioteca.
startup-error = O Patmos não conseguiu abrir a biblioteca. Nada foi apagado. Feche, reinicie o computador e abra de novo; se repetir, mande o arquivo de registro para quem cuida do computador.
startup-library = O Patmos não conseguiu abrir a biblioteca.
startup-window = O Patmos não conseguiu abrir a janela. O problema pode ser a placa de vídeo deste computador.
startup-newer = Uma versão mais nova do Patmos salvou esta biblioteca. Instale a versão mais nova. Nada foi alterado.
startup-damaged = O arquivo da biblioteca está danificado. Nada foi apagado. Se houver cópias feitas antes de uma atualização, elas estão na mesma pasta, com nomes terminados em ".before-" e um número.
startup-log = Os detalhes ficaram no arquivo { $path }

event-default-name = { $weekday ->
    [sun] Domingo
    [mon] Segunda
    [tue] Terça
    [wed] Quarta
    [thu] Quinta
    [fri] Sexta
    [sat] Sábado
   *[other] { $weekday }
}, { $day }/{ $month }
event-date = { $day }/{ $month }/{ $year }

run-order = Roteiro
library = Biblioteca
library-search = Buscar em toda a biblioteca
library-empty = Nenhuma música na biblioteca. Clique em Importar pasta….
library-no-match = Nenhuma música encontrada.
lib-no-match = Nada encontrado.
find-under-sheet = Feche a janela aberta para procurar músicas.
no-lyrics = sem letra

run-meta-count = { $count } itens
import-folder = Importar pasta…
slide-too-long = Texto demais para um slide
on-air-edit = No ar: muda na tela da igreja
on-air-held = No ar: muda em "Pronto"
on-air-hold = Mudar só quando eu terminar
notice-count = 1 de { $total }
notice-no-slides = Esta música não tem slides para mostrar.
notice-one-screen = Nenhum projetor encontrado. Ligue o cabo: o Patmos percebe sozinho.
notice-new-screen = Uma tela nova foi ligada.
notice-use-church-screen = Usar como tela da igreja
projector-disconnected = Projetor desconectado
notice-song = não foi possível abrir a música
notice-video-open-failed = Não foi possível abrir { $name }.

import-report-title = Importação
import-new = { $count ->
    [0] Nenhuma música nova
    [1] 1 música nova
   *[other] { $count } músicas novas
}
import-replaced = { $count ->
    [1] 1 substituída
   *[other] { $count } substituídas
}
import-had = { $count ->
    [1] 1 já estava na biblioteca
   *[other] { $count } já estavam na biblioteca
}
import-problems = { $count } com problema
import-problem-empty = { $file }: o arquivo está vazio.
import-problem-title = { $file }: falta o título.
import-problem-line = { $file }: não deu para entender a linha { $line }.
import-problem-large = { $file }: grande demais para ser uma letra.
import-problem-unreadable = { $file }: não foi possível ler o arquivo.
import-open-new = Abrir em Nova música
import-close = Fechar
import-unreadable = Não foi possível ler essa pasta. Confira se ela ainda está lá e tente de novo.

cancel = Cancelar

export-song = Exportar…
delete-song = Excluir música
song-file-filter = Texto
notice-exported = Exportada para { $file }
notice-export-failed = Não foi possível exportar a música. Escolha outra pasta e tente de novo.

delete-song-title = Excluir música
delete-song-body = Excluir "{ $title }"? Ela sai da biblioteca e de todos os roteiros.
delete-song-on-air = Ela está no ar. Excluir apaga a tela da igreja.
delete-confirm = Excluir

close-live-title = Fechar o Patmos?
close-live-body = Há algo no ar. Fechar o Patmos apaga a tela da igreja.
close-live-yes = Fechar o Patmos
close-live-no = Continuar no Patmos

recovery-event-gone = O evento salvo não existe mais. Criei um evento para hoje.
recovery-item-gone = O item no ar não está mais no roteiro.
recovery-song-unreadable = Não foi possível abrir a música salva.
recovery-empty-arrangement = O arranjo salvo não tem slides.
recovery-open-gone = O item que estava aberto não existe mais.
recovery-slide-gone = O slide que estava aberto não existe mais.
recovery-draft-lost = Não foi possível recuperar o rascunho que você não tinha salvo.
crash-back =
    O Patmos fechou sem querer
    Estava no ar: { $name }, slide { $slide }
crash-back-item =
    O Patmos fechou sem querer
    Estava no ar: { $name }
crash-back-action = Voltar ao ar

save = Salvar
discard-confirm = Descartar
song-error-empty-title = Dê um título à música.
song-error-bad-title = O título não pode começar ou terminar com espaço em branco, nem ter uma quebra de linha.
song-error-bad-artist = O artista não pode começar ou terminar com espaço em branco, nem ter uma quebra de linha.
song-error-bad-key = O tom não pode começar ou terminar com espaço em branco, nem ter uma quebra de linha.
song-error-bad-section-name = O nome da seção { $section } não pode começar ou terminar com espaço em branco, nem ter uma quebra de linha.
song-error-bad-extra-name = O cabeçalho "{ $name }" não pode ser usado.
song-error-bad-extra-value = O valor do cabeçalho { $index } não pode começar ou terminar com espaço em branco, nem ter uma quebra de linha.
song-error-bad-label = O rótulo "{ $label }" precisa ter de 1 a 8 letras ou números.
song-error-duplicate-label = O rótulo "{ $label }" está repetido.
song-error-bad-line = A linha { $line } da seção { $section } não pode ser salva.
song-error-missing-section = O arranjo cita uma seção que não existe.
song-error-arrangement-without-sections = O arranjo tem passos, mas a música não tem seções.
unsynced = não enviado
notice-slide-edit = não foi possível salvar o slide

media = Mídia
media-empty = Nenhuma mídia. Arraste imagens ou vídeos para cá.
media-delete = Excluir
media-delete-title = Excluir mídia
media-delete-body = Excluir "{ $name }"? O arquivo sai da pasta de mídia.
media-delete-uses =
    { $count ->
        [0] Nenhum item do roteiro usa esta mídia.
        [1] 1 item do roteiro usa esta mídia e sairá do roteiro.
       *[other] { $count } itens do roteiro usam esta mídia e sairão do roteiro.
    }

media-drop = Solte para importar
drop-root = Solte no roteiro
drop-deck = Solte neste deck
drop-deck-video = Solte imagens neste deck. Um vídeo não entra nele.
media-file-filter = Mídia
video-play = Reproduzir
video-bar-play = Tocar
video-pause = Pausar
video-restart = Reiniciar
video-seek = Posição
record-row-menu = Opções da linha
video-end = Ao terminar
video-end-background = Voltar ao fundo
video-end-loop = Repetir
video-end-hold = Manter último quadro
video-end-line-background = Ao terminar: volta ao fundo
video-end-line-loop = Ao terminar: repete
video-end-line-hold = Ao terminar: mantém o último quadro
run-item-video = Vídeo
run-item-deck = Deck
run-item-image = Imagem
run-item-announcement = Anúncio
import-running = Importando…
import-progress = Importando { $at } de { $total }: { $name }
import-cancelled = Importação parada: entraram { $done } de { $total }.
import-cancel = Cancelar
import-stopped = Não é possível importar arquivos agora. Reinicie o Patmos.
import-other-event = Os arquivos importados estão na biblioteca. Não foram adicionados, porque outro roteiro está aberto.
notice-media-import = Não foi possível importar { $file }. { $why }
notice-presentation = Exporte como PDF no PowerPoint ou no Google Slides e abra o PDF aqui.
notice-pdf-password = Este PDF tem senha. Salve uma cópia sem senha e abra essa cópia.
notice-pdf-broken = Não foi possível abrir { $file }. O PDF parece estar com defeito: exporte de novo e tente outra vez.
notice-media-unsupported = O Patmos não abre { $ext }. Exporte como JPG ou PNG.
deck-pick-files = Escolher imagens…
deck-pick-folder = Escolher pasta…
deck-file-filter = Imagens
deck-skipped =
    { $count ->
        [1] 1 arquivo não era imagem e foi ignorado.
       *[other] { $count } arquivos não eram imagens e foram ignorados.
    }
deck-none = Nenhuma imagem para montar um deck.
deck-rename = Renomear
deck-rename-title = Renomear deck
deck-interval = Tempo por imagem (modo automático)
deck-interval-off = Desligado
deck-interval-other = Outro…
deck-interval-title = Tempo por imagem
deck-interval-hint = Segundos
deck-interval-invalid = Use um tempo entre 0,3 s e 120 s.
deck-loop = Repetir no fim
deck-remove-image = Excluir imagem
deck-add-images = Adicionar imagens
deck-fit = Ajustar
deck-fit-all = { $count ->
    [1] A única imagem
   *[other] Todas as { $count } imagens
}
deck-fit-selected = { $count ->
    [1] 1 imagem selecionada
   *[other] { $count } imagens selecionadas
}
deck-fit-images = { $count ->
    [1] Ajustar imagem
   *[other] Ajustar { $count } imagens
}
deck-fit-run = Ajustar todas as imagens
deck-fit-mixed = Várias
deck-edit = Editar
deck-duplicate = Duplicar
deck-delete = Excluir
deck-image-removed = Imagem excluída
deck-deleted = { $name } saiu da biblioteca
deck-shared = Este deck também está em outro roteiro
deck-only-here = Só neste roteiro

templates = Aparências
template-duplicate = Duplicar
template-delete = Excluir
template-name = Nome
template-new-name = Nova aparência
template-font = Fonte
template-font-sans = Sem serifa
template-font-serif = Serifada
template-font-display = Display
template-bold = Negrito
template-uppercase = Maiúsculas
template-size = Tamanho
template-wrap = Caracteres por linha
template-color = Cor do texto
template-emphasis = Ênfase
template-outline = Contorno
template-outline-width = Largura do contorno
template-outline-color = Cor do contorno
template-shadow = Sombra
template-shadow-x = Sombra X
template-shadow-y = Sombra Y
template-shadow-blur = Desfoque
template-shadow-color = Cor da sombra
template-position = Posição
template-position-top = Em cima
template-position-middle = No meio
template-position-bottom = Embaixo
template-align = Alinhamento
template-align-left = Esquerda
template-align-center = Centro
template-align-right = Direita
template-line-height = Entrelinha
template-max-lines = Linhas por slide
template-background = Fundo
template-background-none = Nenhum
template-background-missing = Ausente
template-dim = Escurecer
template-sample-short = **Graça** e *paz* de ==Deus==

template-keep-editing = Continuar editando
template-group-text = Texto
template-group-colors = Cores
template-group-position = Posição
template-group-background = Fundo
template-edge-left = Esquerda
template-edge-right = Direita
template-edge-top = Cima
template-edge-bottom = Baixo
template-value-percent = { $n }%
template-value-of-font = { $n }% da fonte
template-value-line = { $n }×
template-sample-line-1 = A **graça** do Senhor Jesus Cristo esteja aqui
template-sample-line-2 = com o *amor* de Deus e a ==comunhão== santa hoje
template-sample-line-3 = do Espírito Santo sobre todos nós agora
template-sample-line-4 = e a paz de Cristo permaneça convosco sempre
template-delete-title = Excluir aparência
template-delete-body = Excluir "{ $name }"? Ela sai da biblioteca. Eventos e itens que a usavam deixam de apontar para ela.
template-discard-title = Descartar as alterações?
template-discard-body = A aparência continua como foi salva.
template-discard-new-body = Esta aparência não será salva.
template-error-name = O nome precisa ter de 1 a 40 caracteres, sem espaço nas pontas e sem quebra de linha.
template-error-duplicate = Já existe uma aparência chamada "{ $name }".
template-error-font = Escolha uma fonte.
template-error-bold = Negrito precisa estar ligado ou desligado.
template-error-uppercase = Maiúsculas precisam estar ligadas ou desligadas.
template-error-size = O tamanho precisa estar entre 0,02 e 0,3.
template-error-wrap = Os caracteres por linha precisam estar entre 10 e 200.
template-error-color = A cor do texto não é válida.
template-error-emphasis = A cor de ênfase não é válida.
template-error-outline = A largura do contorno precisa estar entre 0 e 0,2.
template-error-shadow = O deslocamento da sombra precisa estar entre −0,2 e 0,2, e o desfoque entre 0 e 0,5.
template-error-position = Escolha uma posição.
template-error-align = Escolha um alinhamento.
template-error-margins = Cada margem precisa estar entre 0 e 0,4, e as duas margens opostas precisam somar menos que 0,8.
template-error-line-height = A entrelinha precisa estar entre 0,8 e 2,5.
template-error-max-lines = As linhas por slide precisam estar entre 1 e 12.
template-error-background = O fundo não é válido.
template-error-dim = O escurecimento precisa estar entre 0 e 0,9.
template-error-syntax = O texto da aparência não é válido.


format-bold-tip = Negrito (Ctrl+B)
format-italic-tip = Itálico (Ctrl+I)
format-emphasis-tip = Ênfase (Ctrl+E)

record-timings = Gravar tempos
record-mark = Marcar a linha
record-start = Começar
record-undo = Desfazer
record-finish = Concluir
record-missing = Só o que falta
record-all = Tudo
record-occurrence = Regravar esta ocorrência
record-next = depois:
record-left = faltam { $time }
record-done = Tempos gravados

remote = Controlar pelo celular
remote-paired = Celulares
remote-none = Nenhum celular conectado ainda
remote-revoke = Desconectar
remote-seen-never = nunca conectou
remote-seen-seconds = há { $n } s
remote-seen-minutes = há { $n } min
remote-seen-hours = há { $n } h
remote-no-lan = Nenhum endereço nesta rede (porta { $port })
remote-bind-failed = O remoto não abriu. Feche outros programas que usem a rede e tente de novo.
remote-connected = conectado
remote-joined = { $name } entrou.
remote-aim = Aponte a câmera do celular. Os dois precisam estar no mesmo Wi-Fi.
remote-help = Não funcionou?
remote-help-wifi = Confira o Wi-Fi do celular. A rede de visitantes costuma bloquear.
remote-help-type = Ou digite no navegador do celular:
remote-help-other = Ou tente outro endereço e aponte a câmera de novo:
remote-no-network = Este computador não está em uma rede. Ligue-o ao mesmo Wi-Fi do celular.

obs = OBS
obs-generate = Gerar link do OBS
obs-new-link = Novo link
obs-off = O link usa a mesma conexão do controle pelo celular, que está desligada.
obs-turn-on = Ligar
obs-copy = Copiar
obs-keep = O link atual continua valendo. Novo link mostra o endereço e encerra o anterior.
obs-lyrics = Letra
obs-media = Mídia
obs-card-lyrics = Mostrar a letra na transmissão
obs-step-1 = 1. No OBS, em Fontes, clique em + e escolha Navegador.
obs-step-2 = 2. Cole o link no campo URL.
obs-step-3 = 3. Use largura 1920 e altura 1080.
obs-other = Outro endereço
obs-connect = Trocar de cena quando um vídeo toca
obs-host = Endereço
obs-port = Porta
obs-password = Senha
obs-password-note = Senha da rede local, guardada neste computador.
obs-ws-hint = No OBS: Ferramentas → Configurações do servidor WebSocket
obs-status-off = Desligado
obs-status-connecting = Conectando…
obs-status-connected = Conectado ao OBS { $version }
obs-status-wrong-password = Senha errada: confira em Ferramentas → Configurações do servidor WebSocket.
obs-status-not-found = Não encontrado: abra o OBS e confira o endereço.
obs-status-timeout = Sem resposta: confira o endereço e se o OBS está na mesma rede.
obs-status-other = Não foi possível conectar ao OBS. Confira se ele está aberto e se o endereço está certo.
obs-media-input = Fonte de vídeo
obs-scene-during = Cena durante vídeo
obs-scene-after = Cena depois do vídeo
obs-scene-off = Desligada
obs-test = Testar
obs-source-missing = Fonte não encontrada ({ $name })

sound = Som
sound-device = Saída
sound-default = Padrão do sistema
sound-mute = Mudo
sound-devices-loading = Procurando dispositivos…

shell-editor = Editor
viewer-volume = Volume
viewer-image-remove = Tirar do ar
encaixe-fill = Preencher
encaixe-fit = Ajustar
encaixe-stretch = Esticar
encaixe-original = Original
live-monitor-tag = NO AR
tally-projection-off = Projeção desligada
monitor-program = Programa
monitor-program-only = Programa · só aqui
live-outside = Fora do roteiro · { $title }
monitor-next = Próximo
monitor-background = Fundo: { $name }
monitor-auto-running = Auto · { $time }
monitor-auto-waiting = Auto aguardando · aperte →
monitor-frozen = Congelado · F5
projection-off = Projeção desligada · F7
projection-turn-off = Desligar a projeção e liberar a tela · F7
projection-turn-on = Ligar a projeção · F7
playlist-builtin = Fundos
bg-heading = Fundos
bg-search = Buscar
bg-search-all = Buscar em todos os fundos
bg-search-none = Nenhum fundo encontrado.
bg-colour = Cor
bg-colour-blue = Azul
bg-colour-green = Verde
bg-colour-yellow = Amarelo
bg-colour-orange = Laranja
bg-colour-red = Vermelho
bg-colour-purple = Roxo
bg-colour-white = Branco
bg-colour-black = Preto
bg-colour-grey = Cinza
bg-expand = Expandir fundos
bg-filter-images = Imagens
bg-filter-videos = Vídeos
bg-filter-made = Criados
bg-sort = Ordem
bg-sort-name = Por nome
bg-sort-colour = Por cor
bg-colour-only = Só de uma cor
bg-rows-label = Linhas
bg-more = Mais opções
bg-tile-menu = Opções do fundo
bg-new-look = Novo fundo
bg-rows = { $count ->
    [1] 1 linha
   *[other] { $count } linhas
}
bg-rows-up = Linha anterior
bg-rows-down = Próxima linha
bg-position = Posição dos fundos
bg-empty = Nenhum fundo nesta coleção.
bg-empty-made = Nenhum fundo criado no Patmos nesta coleção.
bg-empty-images = Nenhuma imagem nesta coleção.
bg-empty-videos = Nenhum vídeo nesta coleção.
bg-menu-use = Usar em todo o roteiro
bg-menu-use-song = Usar só em { $name }
bg-use-run = Usar o do roteiro
bg-goes-run = Fundo de todo o roteiro
bg-goes-run-short = Todo o roteiro
bg-goes-song = Fundo só de { $name }
bg-goes-song-short = Só esta música
bg-goes-choosing = Escolha o fundo só neste roteiro
bg-goes-choosing-song = Escolha o fundo desta música
lib-song-background = Fundo desta música…
lib-song-no-background = Sem fundo desta música
bg-tile-own = Desta música
bg-tile-run = Do roteiro
bg-tile-hidden = { $name } · escondido
bg-menu-remove = Tirar fundo
bg-preview = Visualizar
bg-preview-opening = Abrindo o vídeo…
bg-preview-sample = Grande é o Senhor e muito digno de louvor
bg-preview-failed = Não foi possível abrir o vídeo { $name }.

cmd-auto = Auto
view-panel = Roteiro
view-live = Programa
panel-minimize = Minimizar
panel-open = Abrir
view-preview = Prévia
view-graph = Grafo
view-projection = Projeção
menubar-run = Roteiro
menubar-library = Biblioteca
menubar-songs = Músicas
menubar-slides = Slides
menubar-media = Mídia
menubar-announce = Anúncios
menubar-settings = Configurações
menubar-view = Ver
menubar-menu = Menu
menubar-run-new = Roteiros
menubar-run-models = Modelos de roteiro
shortcut-search = Pesquisar
tip-search = Pesquisar tudo: músicas, fundos, slides, roteiros e configurações
shortcut-reset = Limpar tudo
shortcut-hide-text = Esconder texto
shortcut-show-text = Mostrar texto
shortcut-hide-all = Preto
shortcut-show-all = Tirar preto
shortcut-clear-bg = Tirar fundo
shortcut-freeze = Congelar
shortcut-unfreeze = Descongelar
shortcut-stop-ann = Tirar anúncios
step-previous = Anterior
step-next = Próximo
centre-one-click = Um clique põe no ar
centre-hint-double = Dois cliques põem no ar. Com o teclado: o primeiro Enter seleciona, o segundo põe no ar.
centre-hint-single = Um clique ou Enter põe no ar.
centre-nothing = Nada aberto
centre-nothing-body = Clique em um item do roteiro para abri-lo aqui.
centre-item-menu = Opções do item

floating-close = Fechar
floating-placeholder = Em construção.
floating-event-new = Roteiros
floating-event-open = Roteiros
floating-event-types = Modelos de roteiro
floating-church-events = Evento
floating-songs = Músicas
floating-slides = Palavra
floating-media = Mídia
floating-templates = Aparência da letra
floating-connections = Conexões
floating-settings = Configurações
floating-phone = Celular
floating-obs = OBS
floating-sound = Som
floating-output = Tela de saída
floating-language = Idioma
language-restart = Vale na próxima vez que o Patmos abrir.
floating-updates = Atualizações
floating-plugins = Fundo animado
floating-emet = Emet
emet-intro = Ligue o Patmos ao Emet para trazer os cultos, as letras e a mídia.
emet-address = Endereço do Emet
emet-address-help = Quem cuida do Emet sabe o endereço.
emet-address-hint = https://emet.verdadeigreja.com
emet-key = Chave de acesso
emet-key-help = No Emet: Perfil > Chaves de acesso. A chave já diz qual é a igreja.
emet-key-hint = Cole a chave aqui
emet-connect = Conectar
emet-connecting = Conectando…
emet-connected = Conectado a { $church }
emet-reads-only = O Patmos só lê do Emet.
emet-disconnect = Desconectar
emet-none = Nenhum culto nas próximas semanas no Emet.
emet-in-roteiros = Os próximos cultos aparecem em Roteiros, para criar o roteiro.
emet-row = Do Emet
emet-row-loading = Buscando os cultos no Emet…
emet-row-lyrics = Trazer todas as letras
emet-row-retry = Tentar de novo
emet-offline = Sem conexão com o Emet. Esta é a última lista.
emet-card-brought = já no Patmos · { $when }
emet-card-hint = Traz as músicas para o roteiro; a mídia vai para a Biblioteca.
emet-update = Atualizar
emet-update-now = Atualizar agora
emet-planning = Vendo o que mudou no Emet…
emet-plan-title = O que vai mudar
emet-plan-add = Entram no roteiro: { $names }
emet-plan-lyrics = A letra muda: { $names }
emet-plan-kept = Mudaram nos dois lados (a letra do Patmos fica): { $names }
emet-plan-left = Saíram do culto no Emet (continuam no roteiro): { $names }
emet-plan-none = Nenhuma música nova nem letra mudada.
emet-plan-media =
    { $count ->
        [0] O culto não tem arquivos de mídia.
        [one] 1 arquivo de mídia do culto vai para a Biblioteca.
       *[other] { $count } arquivos de mídia do culto vão para a Biblioteca.
    }
emet-plan-locked = O roteiro está bloqueado: as músicas novas não entram.
emet-plan-live = { $name } está no ar: o texto na parede muda.
emet-compare = Comparar letras
emet-run-ready = Roteiro pronto: { $name }
emet-step-lyrics = Baixando as letras…
emet-step-media = Baixando a mídia… { $n } de { $total }
emet-step-plan = Montando o roteiro…
emet-refused = O Emet não aceitou esta chave. Peça uma nova a quem cuida do Emet.
emet-network = Sem conexão com o Emet. Confira a internet e tente de novo.
emet-malformed = O Emet respondeu algo que o Patmos não entendeu. Avise quem cuida do Emet.
emet-too-large = Um arquivo passa do que o Patmos guarda. Avise quem cuida do Emet.
emet-insecure = O endereço precisa começar com https://.
emet-gone = Esse culto não está mais no Emet. Escolha outro.
emet-last-today = Última vez: hoje às { $time }.
emet-last-day = Última vez: { $day } às { $time }.
emet-use-done =
    Pronto: { $items ->
        [1] 1 música no roteiro do culto
       *[other] { $items } músicas no roteiro do culto
    }, { $lyrics ->
        [1] 1 letra
       *[other] { $lyrics } letras
    } e { $media ->
        [1] 1 arquivo de mídia na Biblioteca
       *[other] { $media } arquivos de mídia na Biblioteca
    }.
emet-use-done-failed =
    Pronto: { $items ->
        [1] 1 música no roteiro do culto
       *[other] { $items } músicas no roteiro do culto
    }, { $lyrics ->
        [1] 1 letra
       *[other] { $lyrics } letras
    } e { $media ->
        [1] 1 arquivo de mídia na Biblioteca
       *[other] { $media } arquivos de mídia na Biblioteca
    }. { $failed ->
        [1] 1 não veio.
       *[other] { $failed } não vieram.
    }
emet-lyrics-done =
    { $added ->
        [1] 1 nova
       *[other] { $added } novas
    }, { $updated ->
        [1] 1 atualizada
       *[other] { $updated } atualizadas
    }, { $unchanged ->
        [1] 1 já estava em dia
       *[other] { $unchanged } já estavam em dia
    }, { $failed ->
        [1] 1 não deu
       *[other] { $failed } não deram
    }.
emet-kept-both =
    { $count ->
        [1] 1 letra mudou nos dois lados
       *[other] { $count } letras mudaram nos dois lados
    }
fundo-live = No ar atrás das letras: { $name }
fundo-off = Desligado. Clique num fundo para usá-lo atrás das letras.
fundo-turn-off = Desligar
fundo-help = Um vídeo ou uma imagem do culto tem prioridade, e F4 esconde o fundo.
fundo-only-favorites = Só favoritos
fundo-all = Todos
fundo-new = Novo fundo…
fundo-new-name = Novo fundo
fundo-live-pill = No ar
fundo-more = Mais
fundo-field = Cor do fundo
fundo-light = Cor da luz
fundo-light2 = Luz 2
fundo-light3 = Luz 3
fundo-schemes = Esquemas de cor
fundo-hex = Código
fundo-picker-shade = Tom
fundo-picker-hue = Matiz
fundo-other = Outra…
fundo-other-title = Outra cor
fundo-other-ok = Usar
fundo-other-error = Escreva a cor como #rrggbb, por exemplo #8a4dff.
fundo-cancel = Cancelar
fundo-use = Usar agora
fundo-note-changed = Salva como variação. O original fica como está.
fundo-note-live = Este fundo já está no ar.
fundo-note-preview = A prévia não muda o projetor.
fundo-all-settings = Todos os ajustes…
fundo-menu-edit = Editar…
fundo-menu-favorite = Favoritar
fundo-menu-unfavorite = Tirar dos favoritos
fundo-menu-export = Exportar vídeo…
fundo-menu-delete = Excluir
fundo-delete-title = Excluir fundo
fundo-delete-body = Excluir { $name }? Isso não pode ser desfeito.
fundo-delete-used = Excluir { $name }? Uma música usa este fundo, e volta para o do roteiro.
fundo-back = Fundos
fundo-add-movement = Adicionar movimento
fundo-remove-movement = Excluir movimento
fundo-tab-colours = Cores
fundo-tab-layers = Camadas
fundo-strength = Intensidade
fundo-zoom = Zoom
fundo-variation = Desenho
fundo-hue = Girar cores
fundo-saturation = Saturação
fundo-layer-speed = Rapidez
fundo-search-modelos = Buscar estilos
fundo-keep-colours = Manter minhas cores
fundo-modelos-empty = Nenhum estilo encontrado
fundo-movement = Movimento
fundo-prev-movement = Movimento anterior
fundo-next-movement = Próximo movimento
fundo-brightness = Brilho
fundo-speed = Velocidade
fundo-bpm = BPM
fundo-beats = Batidas por volta
fundo-tap = Bater o ritmo
fundo-vignette = Bordas escuras
fundo-dither = Suavizar degradê
fundo-lyrics = Mostrar letra de exemplo
fundo-preview-sample = Grande é o Senhor
fundo-preview-sample-more = e muito digno de louvor
fundo-speed-value = volta em { $time }
fundo-tip-movement = O desenho que se mexe na tela
fundo-tip-brightness = Deixa o fundo mais claro ou mais escuro
fundo-tip-speed = Tempo até o movimento recomeçar: quanto menor, mais rápido
fundo-tip-bpm = Batidas por minuto da música, para o fundo seguir o ritmo
fundo-tip-beats = Quantas batidas passam até o movimento recomeçar
fundo-tip-tap = Clique no ritmo da música para o fundo acompanhar
fundo-tip-vignette = Escurece os cantos da tela
fundo-tip-dither = Disfarça as listras nas passagens de cor
fundo-tip-strength = Quanto este movimento aparece sobre os outros
fundo-tip-zoom = Aumenta ou diminui o desenho
fundo-tip-variation = Troca a disposição das formas
fundo-tip-hue = Muda as cores deste movimento
fundo-tip-saturation = Deixa as cores mais vivas ou mais apagadas
fundo-tip-layer-speed = Faz este movimento andar mais rápido que o primeiro
fundo-name = Nome
fundo-save = Salvar
fundo-save-new = Salvar como novo
fundo-use-screen = Usar no telão
fundo-save-later = Salvar para depois
fundo-foot = O telão só muda quando você clicar em Usar no telão.
fundo-foot-live = O telão mostra a versão de antes até você clicar em Usar no telão.
fundo-style = Estilo
fundo-see-all = Ver os { $count }
fundo-more-settings = Mais ajustes…
fundo-back-to-page = Voltar
fundo-all-styles = Todos…
fundo-page-settings = Ajustes…
fundo-variation-hint = Mude algo para guardar a variação.
edit-saved = Salvo
fundo-sortear = Sortear
fundo-start-from = Começar de um modelo
fundo-all-colours = Todas…
fundo-keep-on-draw = Ao sortear, manter
fundo-edit-name = Mudar o nome
fundo-change-colour = Mudar uma cor
fundo-custom-colours = Suas cores
fundo-title-edit = Editar fundo
fundo-title-more = Mais ajustes
fundo-title-styles = Todos os estilos
fundo-tab-settings = Ajustes
plugins-look-aurora = Aurora
plugins-look-clouds = Nuvens
plugins-look-rays = Raios de luz
plugins-look-mesh = Malha
plugins-look-silk = Seda
plugins-look-embers = Brasas
plugins-look-aurora-stars = Aurora com estrelas
plugins-look-dawn = Amanhecer
plugins-favorites = Favoritos
plugins-family-navy = Marinho
plugins-family-blue = Azul
plugins-family-gold = Dourado
plugins-family-green = Verde
plugins-family-violet = Violeta
plugins-family-neutral = Neutro
plugins-export-running = Exportando… { $percent }%
plugins-export-done = Exportação pronta.
plugins-export-failed = A exportação falhou.
plugins-export-no-ffmpeg = Este computador não tem o ffmpeg, o programa que grava vídeos.
plugins-export-too-large = Este tamanho é maior do que a placa de vídeo consegue desenhar.
plugins-export-title = Exportar fundo
plugins-export-filter = Vídeo
plugins-export-card = Exportar vídeo
plugins-export-size = Tamanho
plugins-export-fps = Quadros por segundo
plugins-export-format = Formato
plugins-export-go = Exportar…
plugins-export-full-hd = Full HD
plugins-export-4k = 4K
plugins-export-hd = HD
plugins-export-wide = 5760×1200
plugins-export-portrait = 1080×1920
plugins-export-projector = Projetor
plugins-recipe = Receita { $n }
plugins-scene-0 = Aurora
plugins-scene-1 = Nuvens
plugins-scene-2 = Bokeh
plugins-scene-3 = Ondas
plugins-scene-4 = Raios de luz
plugins-scene-5 = Campo de estrelas
plugins-scene-6 = Horizonte
plugins-scene-7 = Brasas
plugins-scene-8 = Neve
plugins-scene-9 = Seda
plugins-scene-10 = Lava
plugins-scene-11 = Malha
plugins-scene-12 = Cáusticas
plugins-scene-13 = Mandala
plugins-scene-14 = Vazamentos de luz
plugins-scene-15 = Nebulosa
plugins-scene-16 = Contornos
plugins-scene-17 = Constelação
plugins-scene-18 = Vitral
plugins-scene-19 = Ondulações
plugins-scene-20 = Raios de sol
plugins-scene-21 = Brilho do sol
plugins-scene-22 = Prado
plugins-scene-23 = Colinas douradas
plugins-scene-24 = Chuva de luz
plugins-scene-25 = Contorno prateado
plugins-scene-26 = Vaga-lumes
plugins-scene-27 = Rio de luz
plugins-scene-28 = Ondas do mar
plugins-scene-29 = Arco-íris
plugins-scene-30 = Dentes-de-leão
plugins-scene-31 = Luz da piscina
plugins-scene-32 = Explosão solar
plugins-scene-33 = Halo solar
plugins-scene-34 = Flor de caleidoscópio
plugins-scene-35 = Anéis poligonais
plugins-scene-36 = Brilho hexagonal
plugins-scene-37 = Linhas fluindo
plugins-scene-38 = Arcos de arco-íris
plugins-scene-39 = Treliça de diamantes
plugins-scene-40 = Raios em explosão
plugins-scene-41 = Faixas deslizantes
plugins-scene-42 = Ondas em meio-tom
plugins-scene-43 = Camadas de papel
plugins-scene-44 = Círculos de Venn
plugins-scene-45 = Cubos isométricos
plugins-scene-46 = Hachura fluida
plugins-scene-47 = Guilhochê
plugins-scene-48 = Facetas de prisma
plugins-scene-49 = Confete
plugins-scene-50 = Fogos de artifício
plugins-scene-51 = Brilho subindo
plugins-scene-52 = Lanternas
plugins-scene-53 = Bolhas
plugins-scene-54 = Pétalas
plugins-scene-55 = Balões de luz
plugins-scene-56 = Fitas de festa
plugins-scene-57 = Luzes de cordão
plugins-scene-58 = Cometas
plugins-scene-59 = Fontes de faíscas
plugins-scene-60 = Festa solar
plugins-scene-61 = Enxame de vaga-lumes
plugins-scene-62 = Tinta marmorizada
plugins-scene-63 = Plasma líquido
plugins-scene-64 = Metal líquido
plugins-scene-65 = Fios fluindo
plugins-scene-66 = Vidro canelado
plugins-scene-67 = Mancha de óleo
plugins-scene-68 = Plumas de fumaça
plugins-scene-69 = Aquarela
plugins-scene-70 = Ondas granuladas
plugins-scene-71 = Fitas fluindo
plugins-scene-72 = Vórtice
plugins-scene-73 = Moiré
plugins-scene-74 = Orbes
plugins-scene-75 = Grade líquida
plugins-scene-76 = Fluxo em meio-tom
plugins-scene-77 = Barras esmaecendo
plugins-scene-78 = Barras inclinadas
plugins-scene-79 = Barras texturizadas
plugins-scene-80 = Barras brilhantes
plugins-scene-81 = Barras sólidas
floating-sheet-fundo = Fundo animado
floating-sheet-text-models = Aparência da letra

menubar-phone-on = Celular · ligado, conectados: { $n }
menubar-obs-warning = OBS · sem conexão
menubar-updates-new = Atualizações · nova versão
settings-updates-current = Versão atual: { $version }
settings-updates-check = Procurar atualização
settings-updates-checking = Procurando…
settings-updates-latest = Você está na versão mais nova.
settings-updates-new = Nova versão { $version }
settings-updates-notes = O que há de novo
settings-updates-install = Baixar e instalar
settings-updates-open-page = Abrir a página da versão
settings-updates-manual = Neste sistema a atualização é manual: baixe a nova versão na página.
settings-updates-confirm-live = Há algo no ar. Instalar fecha o Patmos e tira a saída do ar. Instalar mesmo assim?
settings-updates-confirm = Instalar mesmo assim
settings-updates-cancel = Cancelar
settings-updates-downloading = Baixando… { $percent }%
settings-updates-downloading-unknown = Baixando…
settings-updates-ready = A nova versão foi baixada. Há algo no ar, então o Patmos espera você.
settings-updates-install-now = Instalar agora e fechar o Patmos
settings-updates-auto = Procurar atualizações ao abrir
settings-updates-log = Abrir arquivo de registro
settings-updates-log-caption = Para enviar a quem ajuda com um problema.
settings-updates-error-not-found = Não foi possível encontrar as versões publicadas.
settings-updates-error-network = Sem conexão com o GitHub. Confira a internet e tente de novo.
settings-updates-error-malformed = O GitHub respondeu algo que o Patmos não entendeu.
settings-updates-error-missing = Esta versão não tem instalador para baixar.
settings-updates-error-hash = O arquivo baixado não confere com o esperado e foi descartado. Nada foi instalado.
settings-updates-error-disk = Não foi possível salvar o instalador.
settings-updates-error-install = Não foi possível iniciar o instalador.
settings-phone-off = Desligado
settings-phone-on = Ligado · celulares conectados: { $n }
settings-group-screens = Telas e som
settings-group-links = Conexões
settings-group-system = Sistema
settings-row-screens = Telas
settings-row-obs-down = sem conexão
settings-row-no-projector = sem projetor
settings-row-updates-failed = falhou
settings-row-updates-new = nova versão
settings-sound-volume = Volume · { $n }%
settings-output-windowed = A janela de saída está em modo janela: arraste-a para a tela certa.
settings-output-hint = O Patmos abre nesta tela da próxima vez.
settings-output-program-only-hint = Nada é projetado: a igreja não vê nada até você escolher uma tela.
settings-screen-program-only = Só no Programa
settings-screen-program-only-detail = para testar
settings-church-screen = Tela da igreja
settings-test-pattern = Mostrar teste na tela
settings-lyric-change = Troca da letra
settings-lyric-smooth = Transição suave da letra
settings-resume-live = Retomar a projeção ao abrir
settings-resume-live-hint = Desligado: o Patmos abre com a tela da igreja vazia.

run-event = Evento
run-lock = Travar para rodar
run-unlock = Destravar para montar
run-sections = Seções
run-sections-add = Seção
run-one-section = Manter só uma seção aberta
run-save-template = Salvar como modelo de roteiro
run-overwrite-template = Sobrescrever o modelo deste roteiro
run-close = Fechar o roteiro
run-row-up = Subir
run-row-down = Descer
run-row-remove = Tirar
run-row-menu = Item
run-section-menu = Seção
run-section-menu-auto = Seção  ·  autoplay ligado
run-section-name = Nome da seção
run-empty = Nada no roteiro ainda
run-first-song = Adicionar música
run-add = Adicionar
run-add-song = Música
run-add-media = Mídia
run-add-slide = Slide
run-section-add = Adicionar nesta seção
run-add-section = Seção
run-choose-background = Fundo só neste roteiro…
run-use-background = Usar fundo do roteiro
run-rename = Renomear
run-heading-name = Nome do roteiro
run-rename-title = Renomear
run-rename-empty = O nome não pode ficar vazio.
run-rename-duplicate = Já existe um anúncio com esse nome.
show-in-folder = Mostrar na pasta
show-in-folder-failed = Não foi possível abrir a pasta.
run-template-run = Usar a do roteiro
item-model = Aparência da letra
item-fit = Como preencher a tela
item-rename = Renomear…
run-overwrite-title = Sobrescrever o modelo?
run-overwrite-body = O modelo "{ $name }" passa a ter as seções e o checklist deste roteiro.
run-overwrite-yes = Sobrescrever
run-remove-live-title = Tirar o item no ar?
run-remove-live-body = Este item está no ar. Ao tirá-lo do roteiro, ele sai da tela.
run-remove-live-yes = Tirar
run-close-title = Fechar o roteiro?
run-close-body = Há algo no ar. Fechar o roteiro encerra o que está no ar.
run-confirm-no = Cancelar
run-row-remove-many = Tirar { $count } itens
run-removed-many = { $count } itens saíram do roteiro
run-remove-many-title = Tirar { $count } itens?
run-remove-many-live = Um deles está no ar. Ao tirá-los, ele sai da tela.
run-remove-section-title = Tirar a seção { $name }?
run-remove-section-body = { $count ->
    [1] Ela tem 1 item. Tire só a seção e o item fica no roteiro, ou tire os dois.
   *[other] Ela tem { $count } itens. Tire só a seção e os itens ficam no roteiro, ou tire tudo.
}
run-remove-section-live = Um deles está no ar: ao tirar os itens, ele sai da tela.
run-remove-section-only = Só a seção
run-remove-section-items = Tirar também os itens
run-locked-notice = O roteiro está travado. Destrave para mudar os itens.
run-section-pin = Fixar em todos os roteiros
run-section-unpin = Deixar de fixar
run-section-fixed = Em todos os roteiros
run-add-fixed = { $name } (fixa)
run-remove-fixed-body = { $count ->
    [0] Ela está em todos os roteiros.
    [1] Ela está em todos os roteiros, com 1 item. As músicas, os slides e a mídia ficam na Biblioteca.
   *[other] Ela está em todos os roteiros, com { $count } itens. As músicas, os slides e a mídia ficam na Biblioteca.
}
run-remove-fixed-live = O que está no ar sai da tela.
run-remove-fixed-here = Só neste roteiro
run-remove-fixed-everywhere = De todos os roteiros
run-fixed-done = { $name } está em todos os roteiros
run-unfixed-done = { $name } ficou só neste roteiro
run-removed-here = { $name } saiu deste roteiro
run-removed-everywhere = { $name } saiu de todos os roteiros
run-fixed-locked = Mudou também no roteiro travado: { $name }
undo = Desfazer
undo-on-air = Este item está no ar
run-removed = { $name } saiu do roteiro
reset-done = Tudo saiu da tela
fundo-discarded = Alterações descartadas
run-drop-busy = Termine o que está aberto no centro antes de soltar arquivos.
check-foot = Checklist
check-foot-count = { $done }/{ $total }
check-foot-empty = Este roteiro ainda não tem checklist. Escreva o primeiro item abaixo.
check-new-ph = Escreva um item e tecle Enter
check-remove = Excluir item
an-new-name = Novo anúncio
an-new-row = + Novo anúncio
an-name = Nome
an-text = Texto
an-text-ph = O texto do anúncio
an-preview = Prévia
an-pos-top = Em cima
an-pos-centre = No meio
an-pos-bottom = Embaixo
an-motion-still = Fixo
an-motion-scroll = Rolando
an-where-top = em cima
an-where-centre = no meio
an-where-bottom = embaixo
an-how-still = fixo
an-how-scroll = rolando
an-secs-n = { $n } s
an-forever = Até tirar
an-on-air-pill = NO AR
an-hint = F6 tira todos os anúncios do ar.
an-put-on-air = Pôr no ar
an-take-off = Tirar do ar
an-delete = Excluir
an-delete-title = Excluir anúncio
an-delete-body = Excluir "{ $name }" da biblioteca?
an-none = Nenhum anúncio. Crie o primeiro.
run-announce-publish = Pôr no ar
run-announce-section = Anúncios
orders-upcoming = Próximos
orders-past = Anteriores
orders-none = Nenhum.
orders-open-tag = aberto
orders-new = Novo roteiro · começar de
orders-no-sections = sem seções
orders-copy-of = Cópia de { $name }
orders-edit-templates = Editar modelos…
orders-day = Dia
orders-day-back = Dia anterior
orders-day-on = Próximo dia
orders-time = Horário
orders-time-other = Outro
orders-hint = O novo roteiro fica aberto no lugar do atual.
orders-today = hoje
orders-tomorrow = amanhã
orders-yesterday = ontem
orders-more = Mais opções
orders-rename = Renomear
orders-reschedule = Mudar dia e horário
orders-delete = Excluir
orders-editing = Editar roteiro
orders-copy-last = Copiar o último
orders-copy-none = Nenhum nesse dia da semana
setup-save-run = Salvar
setup-cancel = Cancelar
orders-deleted = Roteiro "{$name}" excluído
orders-date = { $weekday ->
    [sun] dom
    [mon] seg
    [tue] ter
    [wed] qua
    [thu] qui
    [fri] sex
    [sat] sáb
   *[other] { $weekday }
} { $day } { $month ->
    [m1] jan
    [m2] fev
    [m3] mar
    [m4] abr
    [m5] mai
    [m6] jun
    [m7] jul
    [m8] ago
    [m9] set
    [m10] out
    [m11] nov
    [m12] dez
   *[other] { $month }
}
setup-mode-blank = Em branco
setup-create = Criar roteiro
templates-duplicate = Duplicar
templates-copy-name = { $name } (cópia)
setup-new-template = + Novo modelo
setup-no-templates = Nenhum modelo de roteiro ainda.
setup-open = Abrir
setup-copy = Copiar
setup-confirm-create = Criar um novo roteiro?
setup-confirm-create-body = Há algo no ar. Criar o roteiro encerra o que está no ar.
setup-confirm-open = Abrir outro roteiro?
setup-confirm-open-body = Há algo no ar. Abrir outro roteiro encerra o que está no ar.
setup-confirm-yes = Continuar
setup-confirm-no = Cancelar
setup-name = Nome
setup-sections = Seções
setup-times = Horários
setup-checklist = Checklist
setup-add-section = + Seção
setup-add-time = + Horário
setup-add-check = + Item
setup-remove = Excluir
setup-new-template-name = Novo modelo
setup-error-name = Dê um nome ao modelo.
setup-error-time = Há um horário que não é HH:MM.
setup-error-duplicate = Já existe um modelo com este nome.

auto-open = Autoplay da seção…
run-auto-mark = AUTO
auto-title = Autoplay da seção
auto-count = { $n } itens com imagem, vídeo ou slides
auto-secs = Segundos por item
auto-secs-value = { $seconds } s
auto-end = Ao chegar no fim
auto-once = Parar
auto-loop = Recomeçar
auto-transition = Transição entre itens
auto-tr-cut = Corte
auto-tr-fade = Esmaecer
auto-start = Iniciar autoplay
auto-stop = Parar autoplay
auto-section-empty = Esta seção não tem imagem, vídeo nem slides.

song-live-tag = NO AR
# The slide that the next step shows: a word and the key.
song-next-tag = Próximo →
song-end = Fim da música
song-end-next = Fim da música · { $key } próximo item
why-last-slide-next = Este é o último slide. { $key } abre o próximo item.
song-slides-empty = Esta música não tem slides.
song-slide-edit = Editar texto
song-slide-update = Atualizar
song-slide-cancel = Cancelar
song-slide-note-heading = Nota
song-search-slides = Buscar na letra ({ $key })
find-in-lyrics = Buscar na letra
song-search-none = Nenhum
song-search-prev = Slide anterior com a palavra
song-search-next = Próximo slide com a palavra

song-preview-empty = Escolha um slide para ver aqui

text-models-locked = A aparência Padrão não pode ser alterada nem excluída. Crie uma nova a partir dela.

lib-used = No roteiro
lib-used-again = No roteiro · +1
lib-kind-song = Letra
lib-kind-slides = Slides
lib-kind-announcement = Anúncio
lib-in-run = No roteiro
lib-upload = Trazer do computador
lib-upload-filter = Imagens, vídeos e letras

lib-slides-empty = Nenhum deck ainda. Crie um novo acima.
lib-use-background = Usar como fundo do roteiro
lib-tab-all = Tudo
lib-hint-all = Clique para escolher; Ctrl ou Shift escolhem vários.
lib-all-empty = A biblioteca está vazia
lib-tab-songs = Letras
lib-tab-slides = Slides
lib-tab-media = Mídia
lib-tab-announce = Anúncios
lib-pane-background = Usar como fundo
lib-create = Criar
lib-make-from-this = Criar a partir deste
lib-make-image = Imagem
lib-make-variation = Variação
lib-from-slides = Slides
lib-from-lyrics = Letra
lib-export-file = Exportar…
lib-exported = Arquivo exportado
lib-linked-to = Ligado a
lib-announcement-made = Anúncio “{ $name }” criado
lib-make-copy = Cópia
lib-copy-name = { $name } (cópia)
lib-slides-made = Slides “{ $name }” criados
lib-make-video = Vídeo
lib-making-video = Criando o vídeo…
lib-video-made = Vídeo “{ $name }” criado
lib-making-image = Criando a imagem…
lib-make-image-failed = Não foi possível criar a imagem.
lib-image-made = Imagem “{ $name }” criada
lib-look-deleted = Fundo “{ $name }” excluído
lib-tab-looks = Fundos animados
lib-looks-empty = Nenhum fundo animado guardado. Use “Criar” para fazer um.
lib-nothing-named = Nada com “{ $name }”
lib-create-look-named = Criar o fundo “{ $name }”
lib-make-song = Letra
lib-make-look = Fundo animado
lib-make-look-hint = Criar um fundo que se mexe
lib-make-slides = Slides de imagens…
lib-make-slides-folder = Slides de uma pasta…
lib-make-announcement = Anúncio
lib-make-files = Trazer do computador…
lib-make-lyrics = Importar pasta de letras…
lib-make-song-hint = Escrever ou colar a letra
lib-make-slides-hint = Escolher imagens do computador
lib-make-slides-folder-hint = Todas as imagens de uma pasta
lib-make-announcement-hint = Um texto sobre a projeção
lib-make-files-hint = Imagens, vídeos e letras
lib-make-lyrics-hint = Várias letras de uma vez
lib-pick-item = Escolha um item para ver o que fazer com ele.
lib-chosen-n = { $count } escolhidos
lib-order-title = Ordem
lib-only-title = Mostrar só
lib-only-collection = Uma coleção…
lib-only-colour = Uma cor…
lib-only-all = Tirar o filtro
lib-order-recent = Usados há pouco
lib-order-name = Por nome
lib-view-tiles = Ver em quadros
lib-view-list = Ver em lista
outside-edit = Adicione ao roteiro para mudar as imagens ou o nome.
lib-show-now = Pôr no ar
lib-add-in = Adicionar em { $section }
lib-add-n-in = Adicionar { $count } em { $section }
lib-add-end = Adicionar no fim do roteiro
lib-add-n-end = Adicionar { $count } no fim do roteiro
lib-text-look-row = Aparência da letra…
lib-import-row = + Importar pasta…
lib-filter-images = Imagens
lib-filter-videos = Vídeos
lib-import-media = Importar…
lib-all-media = Toda a mídia
lib-new-collection = + Nova coleção
lib-collection-name = Nome da coleção
lib-collection-in = Pôr em { $name }
lib-collection-out = Tirar de { $name }
lib-collection-taken = Já existe uma coleção com esse nome.
lib-collection-deleted = Coleção { $name } excluída. As mídias continuam na biblioteca.
lib-hint-songs = Clique numa música para ver; Enter adiciona.
lib-hint-media = Clique para escolher; Ctrl ou Shift escolhem vários.
lib-hint-slides = Clique num deck para escolher.
lib-hint-chosen =
    { $count ->
        [one] 1 escolhido
       *[other] { $count } escolhidos
    }
preview-slides =
    { $count ->
        [one] 1 slide
       *[other] { $count } slides
    }
preview-arrangement = Arranjo
preview-more = Mais ações
preview-new-version = Nova versão
preview-rename-version = Renomear versão
preview-delete-version = Excluir versão

version-edit = Editar

version-rename-hint = Nome da versão
version-delete-title = Excluir versão
version-delete-body = Excluir a versão "{ $name }" de "{ $title }"?
version-delete-uses =
    { $count ->
        [0] Nenhum item do roteiro usa esta versão.
        [1] 1 item do roteiro usa esta versão e passará para a primeira versão.
       *[other] { $count } itens do roteiro usam esta versão e passarão para a primeira versão.
    }

page-back = Voltar
edit-song = Editar música
song-editor-version-taken = Esta música já tem uma versão com esse nome.

## The song page (part 05)
song-page-add-version = Nova versão (cópia desta)
song-page-more = Mais
song-page-rename-version = Renomear versão
song-page-delete-version = Excluir versão
song-page-lyrics-hint = Cole ou digite a letra. Linha em branco separa as estrofes; [Nome] dá nome a uma seção.
song-page-split-stanza = Estrofe
song-page-split-one = 1 linha
song-page-scope-here = Só neste roteiro
song-page-scope-song = Na música
song-page-restore = Usar o da música
song-page-arrangement = ARRANJO  ·  ARRASTE PARA MUDAR
song-page-slides = SLIDES  ·  { $n }
song-page-add-section = + Adicionar seção
song-page-done = Pronto
song-page-saved = Alterações salvas  ·  Ctrl+Z desfaz
song-page-unsaved = Não salvo: { $why }
song-page-copy-name = Cópia { $n }
song-page-rename-title = Renomear versão

# Nova música (part 05, ticket 04)
new-song-title = Nova música
new-song-verse = Verso
new-song-adding = Adicionando em { $section }
new-song-end = Fim do roteiro
new-song-adding-end = Adicionando no fim do roteiro
new-song-paste = 1   COLE A LETRA
new-song-paste-hint = Cole a letra aqui. A primeira linha é o título; linha em branco separa as estrofes.
new-song-paste-hint-author = Cole a letra aqui. A primeira linha é o título e a segunda, o autor; linha em branco separa as estrofes.
new-song-paste-hint-lyrics = Cole a letra aqui, desde a primeira linha; linha em branco separa as estrofes.
new-song-check = 2   CONFIRA
new-song-title-line = Título na 1ª linha
new-song-author-line = Autor na 2ª linha
new-song-title-field = Título
new-song-artist-field = Autor
new-song-artist-hint = Opcional
new-song-split = LINHAS POR SLIDE
new-song-look = { $count ->
    [0] FICA ASSIM
    [1] FICA ASSIM  ·  1 SLIDE
   *[other] FICA ASSIM  ·  { $count } SLIDES
}
new-song-esc = Esc descarta.
new-song-save-only = Só salvar
new-song-save-add = Salvar e adicionar
new-song-save-add-in = Salvar e adicionar em { $section }
new-song-exists = Já existe: { $song }
new-song-use = Usar essa
new-song-as-version = Salvar como versão
new-song-version-name = Versão { $number }
new-song-discard-title = Descartar a música?
new-song-discard-body = A letra colada não foi salva.

## Aparência da letra (página)
text-look-title = Aparência da letra
text-look-new = Novo
text-look-used-by =
    { $count ->
        [one] usado por 1 música
       *[other] usado por { $count } músicas
    }
text-look-sample-short = Verso curto
text-look-sample-long = Verso longo
text-look-group-outline = Contorno
text-look-shadow-on = sombra
text-look-off = nenhum
text-look-colour-white = branco
text-look-colour-black = preto
text-look-colour-grey = cinza
text-look-colour-yellow = amarelo
text-look-colour-orange = laranja
text-look-colour-red = vermelho
text-look-colour-pink = rosa
text-look-colour-purple = roxo
text-look-colour-blue = azul
text-look-colour-green = verde

# Gravar tempos (09-recording)
record-key-space = Espaço
record-now = Agora · linha { $n } de { $total }
record-lines = { $count ->
    [one] { $count } linha
   *[other] { $count } linhas
}
record-marking = marcando…
record-hint = Toque a música; Espaço quando cada linha começa.

start-title = Três passos para começar
start-skip = Pular
start-screen = Tela da igreja
start-screen-found = Encontramos: { $name }.
start-screen-how = Mostre a imagem de teste e veja se ela aparece na parede.
start-screen-look = Olhe para a parede. A imagem de teste está lá?
start-screen-none = Ligue o projetor ou a TV neste computador. Ele aparece aqui sozinho.
start-screen-later = Se ele não está com você agora, faça os outros passos antes.
start-screen-test = Mostrar teste
start-screen-seen = Sim, apareceu
start-screen-other = Outra tela…
start-screen-unnamed = Projetor
start-songs = Músicas
start-songs-1 = Cole a letra de uma música,
start-songs-2 = ou importe uma pasta com os arquivos de letra que você já tem.
start-songs-paste = Colar uma letra
start-songs-folder = Importar pasta…
start-run = Primeiro roteiro
start-run-1 = Coloque as músicas na ordem do culto.
start-run-2 = Depois é só clicar em cada slide.
start-run-make = Montar o roteiro
start-emet = A igreja usa o Emet? Conecte e ele traz as músicas e o roteiro do culto.
lib-create-song = Criar a letra “{ $name }”
bg-import-title = Importar fundos

ready-title = Antes do culto
ready-again = Conferir de novo
ready-checking = Conferindo…
ready-good = Tudo pronto
ready-problems = { $count ->
    [1] 1 item com problema
   *[other] { $count } itens com problema
}
ready-all-fine = Os arquivos, as músicas, a tela e o som estão prontos.
ready-screen = Tela da igreja
ready-sound = Som
ready-background = Fundo do roteiro
ready-video-missing = O vídeo { $file } não está mais na pasta.
ready-image-missing = A imagem { $file } não está mais na pasta.
ready-video-damaged = O vídeo { $file } não abre.
ready-image-damaged = A imagem { $file } não abre.
ready-pictures = { $bad } das { $total } imagens não abrem.
ready-no-slides = A música não tem nenhum slide.
ready-no-projector = O projetor não está ligado neste computador.
ready-sound-gone = A saída de som escolhida não está ligada.
ready-muted = O som está mudo, e há vídeo no roteiro.
ready-fix-file = Escolher o arquivo…
ready-fix-item = Abrir o item
ready-fix-screens = Abrir Telas
ready-fix-sound = Abrir Som
ready-choose-title = Escolher o arquivo
ready-wrong-kind = Escolha um arquivo do mesmo tipo: imagem no lugar de imagem, vídeo no lugar de vídeo.
sound-test-heading = Teste
sound-test = Testar som
sound-test-hint = Toca um som curto na saída escolhida. O volume é o do culto.
sound-test-muted = Desligue o mudo para testar.
sound-test-failed = O som não tocou. Escolha outra saída de som.

# A busca de tudo (Ctrl/Cmd+K)
find-words-lyrics = músicas canções hinos
find-any-hint = Buscar música, fundo, slide, roteiro ou configuração
find-any-recent = Abertos por último
find-any-found = Encontrados
find-any-none = Nada para mostrar
find-any-open = Abrir
find-any-use = Usar agora
find-any-show = Ver na biblioteca
find-any-fundo = Fundo
find-any-setting = Configuração
find-any-volume = Volume
fundo-used = Fundo em uso: { $name }
# Other words people type for a setting, in any order.
find-words-screen = projetor projeção telão tv televisão hdmi monitor segunda tela
find-words-test-screen = projetor telão padrão imagem de teste
find-words-smooth = fade transição suave animação
find-words-lyric-time = fade transição atraso tempo velocidade milissegundos
find-words-resume = continuar voltar iniciar abrir projetor
find-words-sound-output = som áudio caixa caixas mesa fone microfone dispositivo placa hdmi
find-words-volume = som áudio alto baixo altura
find-words-mute = som áudio silêncio silenciar sem som
find-words-test-sound = som áudio teste ouvir
find-words-remote = celular telefone controle remoto wifi qr
find-words-address = ip rede link url servidor
find-words-paired = celulares telefones aparelhos revogar tirar excluir
find-words-obs = obs transmissão live youtube cena gravação stream
find-words-obs-links = obs transmissão navegador legenda letra stream
find-words-password = senha chave token acesso login
find-words-language = língua idioma inglês português english
find-words-updates = versão nova atualizar novidades
find-words-log = erro problema suporte ajuda log
find-any-add = Adicionar ao roteiro
find-any-close = Fechar
find-any-song = Música
find-any-announcement = Anúncio
find-any-section = Seção
find-any-run = Roteiro
find-any-page = Página
find-any-create = Criar
find-any-image = Imagem
find-any-video = Vídeo
find-any-images = { $count ->
    [1] 1 imagem
   *[other] { $count } imagens
}
find-any-run-unnamed = Roteiro sem nome
find-any-new-run = Novo roteiro
find-any-new-announcement = Novo anúncio
find-any-new-song = Nova música "{ $name }"
find-any-new-song-note = Abre a página, com o título


# Tips and why a control is dimmed (15-ux/44)
tip-reset = Limpar tudo: tira tudo da tela. Desfazer traz de volta.
tip-hide-text = Esconder texto: a igreja vê o fundo sem a letra.
tip-black = Preto: a tela da igreja fica toda preta.
tip-clear-background = Tirar fundo: a letra fica sobre preto.
tip-freeze = Congelar: a igreja continua vendo este slide enquanto você mexe.
tip-stop-announcements = Tirar anúncios: os anúncios saem da tela.
tip-auto = Auto: os slides avançam sozinhos.
tip-previous = Anterior: volta um slide.
tip-next = Próximo: avança um slide.
why-nothing-on-air = Nada no ar
why-video = Não vale para um vídeo
why-images = Não vale para imagens
why-recording = Gravando os tempos
why-no-announcement = Nenhum anúncio no ar
why-first-slide = Este é o primeiro slide
why-last-slide = Este é o último slide
why-busy = Termine o que está aberto no centro
why-nothing-open = Nada aberto
why-choose-song = Escolha uma música
why-choose-media = Escolha um arquivo
why-choose-deck = Escolha um deck
why-choose-announcement = Escolha um anúncio
why-choose-item = Escolha um item
lib-look = Fundo animado
why-look = Um fundo animado não entra no roteiro
run-locked = O roteiro está travado
bar-mark-black = Preto · F3
bar-mark-frozen = Congelado · F5
song-waiting-tag = Esperando
notice-black-waiting = A tela está em preto · F3
record-discarded = Gravação descartada
view-shortcuts = Atalhos
shortcuts-title = Atalhos do teclado
shortcuts-slides = Slides
shortcuts-screen = Tela
shortcuts-find = Procurar
shortcuts-build = Montar
key-space = Espaço
sc-next = Próximo slide
sc-previous = Slide anterior
sc-step = Trocar de slide, mesmo ao escrever
sc-section = Ir para a parte 1 a 9
sc-enter = Pôr no ar o que está marcado
sc-play = Tocar ou pausar o vídeo
sc-restart = Recomeçar o vídeo
sc-seek = Voltar ou avançar 5 s
sc-item = Abrir o item anterior ou o próximo
sc-black = Preto
sc-text = Esconder a letra
sc-background = Tirar o fundo
sc-freeze = Congelar
sc-announce = Tirar os anúncios
sc-projection = Ligar ou desligar a projeção
sc-reset = Limpar tudo
sc-find = Procurar música ou na letra aberta
sc-find-slides = Procurar nos slides
sc-shortcuts = Esta página
sc-escape = Fechar ou voltar
sc-undo = Desfazer
sc-select-all = Selecionar tudo
sc-remove = Tirar do roteiro
sc-move = Mover no roteiro
shortcuts-clicker = Passador de slides: avançar e voltar mudam o slide.
video-left = faltam { $time }
# What a failure says: what happened and what to do.
error-generic = Não deu certo. Nada foi perdido. Tente de novo; se repetir, veja Configurações ▸ Atualizações ▸ Abrir arquivo de registro.
error-disk-full = O disco está cheio. Libere espaço e tente de novo.
error-permission = O Patmos não tem permissão para esse arquivo ou pasta. Escolha outro lugar.
error-file-gone = O arquivo não está mais no lugar. Se estava num pendrive, ligue-o de novo.
error-file = Não foi possível ler ou gravar um arquivo. Tente de novo; se repetir, veja Configurações ▸ Atualizações ▸ Abrir arquivo de registro.
error-song-file = Esse arquivo de música não pôde ser lido. Abra-o e confira o título e as seções.
error-not-found = Isso já foi excluído da biblioteca. Feche a tela e abra de novo.
error-already-open = O Patmos já está aberto em outra janela. Feche-a e tente de novo.
error-bad-date = Essa data não existe. Escolha outra.
error-unsupported-media = O Patmos não abre esse tipo de arquivo. Exporte como JPG ou PNG.
error-built-in = Esse vem com o Patmos e não pode ser excluído.
error-duplicate = Já existe um com o nome { $name }. Escolha outro nome.
error-template = Essa aparência tem um valor que o Patmos não aceita. Confira os campos.
error-timing = Os tempos gravados desta música não puderam ser lidos. Grave os tempos de novo.
error-migration = A biblioteca não pôde ser atualizada para esta versão. Ela continua como estava. Mande o arquivo de registro para quem cuida do computador.
error-not-song = Isso só vale para uma música.
error-wrong-media = Aqui entra o outro tipo de arquivo: confira se precisa de imagem ou de vídeo.
error-empty-deck = Um deck precisa de pelo menos uma imagem.
error-empty-name = Dê um nome.
error-last-version = A música precisa de pelo menos uma versão.
error-empty-label = Escreva o texto do item.
error-bad-time = Escreva o horário assim: 19:30.
error-encaixe = Escolha Preencher, Ajustar, Esticar ou Original.

## Cópia de segurança
floating-backup = Cópia de segurança
backup-what = Um arquivo com as músicas, os roteiros e as mídias. Guarde-o em outro computador ou num pendrive.
backup-without = Chaves de acesso e celulares pareados ficam de fora.
backup-save = Salvar cópia…
backup-restore = Restaurar…
backup-restore-hint = Restaurar troca a biblioteca pela da cópia quando o Patmos abrir de novo. A de agora fica guardada ao lado.
backup-last = Última cópia: { $when }
backup-never = Nenhuma cópia foi feita ainda.
backup-saved = Cópia salva em { $file }
backup-ready = Cópia pronta. Feche o Patmos e abra de novo para usá-la.
backup-live = Não dá para restaurar com algo no ar. Encerre antes.
backup-damaged = Este arquivo não é uma cópia inteira do Patmos. Nada mudou.
backup-newer = Esta cópia foi feita por um Patmos mais novo. Atualize o Patmos e tente de novo.
backup-saving = Salvando a cópia…
backup-reading = Lendo a cópia…
backup-restored = Cópia restaurada. A biblioteca anterior está em { $folder }
backup-save-title = Salvar cópia de segurança
backup-restore-title = Restaurar cópia de segurança
backup-filter = Cópia do Patmos
startup-restore-failed = Não foi possível restaurar a cópia. A biblioteca anterior está na pasta before-restore, ao lado dos dados do Patmos.

## Comparar
compare-open = Comparar com a do Emet
compare-patmos = NO PATMOS
compare-emet = DO EMET
compare-changed = { $count ->
        [1] 1 linha diferente
       *[other] { $count } linhas diferentes
    }
compare-same = As duas letras são iguais.
compare-use-patmos = Usar a do Patmos
compare-use-emet = Usar a do Emet
compare-used-emet = A letra do Emet está em uso. A anterior ficou como a versão "Patmos".
programa-place = Onde mostrar o Programa
programa-in-panel = Neste painel
programa-floating = Janela flutuante
programa-under = Abaixo do roteiro
programa-close = Fechar a janela
programa-resize = Arraste para mudar o tamanho
programa-drop = Solte o Programa aqui

# Names a screen reader gives to what is only drawn
window-maximize = Maximizar janela
window-restore = Restaurar janela
window-close = Fechar janela
deck-card-name = Imagem { $n }
edit-file-back = Biblioteca
edit-file-name = Nome
edit-file-fit = Encaixe na tela
edit-file-collections = Coleções
edit-file-preview = Prévia. O projetor não muda enquanto você edita.
edit-file-new-collection = + Nova
edit-file-new-collection-title = Nova coleção
edit-file-on-air = No ar: o que você mudar aparece no projetor.
edit-deck-from-library = Da biblioteca
edit-deck-add-pictures = + Imagem
edit-deck-picture = Imagem
edit-deck-earlier = Antes
edit-deck-later = Depois
edit-deck-remove = Tirar
