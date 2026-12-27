#!/usr/bin/env bash
# Make the sample library of the volunteer test (docs/design/15-ux/tickets/38): ten songs written
# for it, six backgrounds, a video with sound, notices, and a run order for today. Needs ffmpeg.
# Make it again before each volunteer, so each one finds it as new.
# Usage: scripts/volunteer-test-library.sh <new folder>
# Then: patmos --data-dir <new folder>/biblioteca --no-update-check
set -euo pipefail
[ $# -eq 1 ] || { echo "usage: $0 <new folder>" >&2; exit 2; }
if [ -e "$1" ]; then echo "already there, not touched: $1" >&2; exit 1; fi
command -v ffmpeg >/dev/null || { echo "ffmpeg is needed" >&2; exit 1; }
mkdir -p "$1/biblioteca" "$1/arquivos"
out=$(cd "$1" && pwd)
files="$out/arquivos"
make() { ffmpeg -v error -nostdin "$@"; }
still() { # name, two colours
  make -f lavfi -i "gradients=s=1920x1080:c0=$2:c1=$3:x0=0:y0=0:x1=1920:y1=1080:n=2:seed=1:d=1" -frames:v 1 -q:v 3 "$files/$1.jpg"
}
still Azul 0x0b2a5b 0x2f7fc1 & still Dourado 0x5a3a08 0xd9a441 &
still Verde 0x0c3b2a 0x4a9a6a & still Vinho 0x3a0b1e 0x9a3354 &
moving() { # name, colours, seconds
  make -f lavfi -i "gradients=s=1280x720:c0=$2:c1=$3:n=2:speed=0.02:seed=3:r=30:d=$4" -c:v libx264 -preset veryfast -pix_fmt yuv420p "$files/$1.mp4"
}
moving Luzes 0x1a1035 0xb8862f 12 & moving Ondas 0x04263a 0x2a8fa8 12 &
make -f lavfi -i "testsrc2=s=1280x720:r=30:d=40" -f lavfi -i "sine=f=330:d=40" -filter:a volume=0.2 \
  -c:v libx264 -preset veryfast -pix_fmt yuv420p -c:a aac -shortest "$files/Vídeo da missão.mp4" &
notice() { # name, colour, text
  make -f lavfi -i "color=c=$2:s=1920x1080:d=1" -vf "drawtext=text='$3':fontcolor=white:fontsize=110:x=(w-tw)/2:y=(h-th)/2" -frames:v 1 "$files/$1.png"
}
notice "Aviso 1" 0x20304a "Almoço no domingo" & notice "Aviso 2" 0x3a2a4a "Ensaio na quinta" &
for job in $(jobs -p); do wait "$job"; done
cat > "$out/letra para colar.txt" <<'TXT'
Novo dia

Um novo dia vem nascendo
E a cidade despertou
O silêncio foi embora
Quando o povo se juntou

Canta, novo dia
Canta sem parar
Toda a nossa rua
Hoje vai cantar

Quem dormiu com a tristeza
Acordou para sorrir
A janela está aberta
Já é hora de sair
TXT
cd "$(dirname "$0")/.."
cargo run -q -p patmos-library --example volunteer_test -- "$out/biblioteca" "$files"
rm -rf "$files"
echo "$out"
