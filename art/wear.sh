#!/bin/sh
# pictures of every outfit (needs a --features dev build)
export LEVI_WEAR="$(cygpath -w "$PWD/assets/wear.pack")"
for w in wear wear2 wear3; do ./target/fast/Levi.exe --shot art/out/$w.bmp $w & done; wait
python -c "
from PIL import Image
for w in ('wear','wear2','wear3'): Image.open(f'art/out/{w}.bmp').save(f'art/out/{w}.png')"
