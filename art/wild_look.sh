#!/bin/sh
# pictures of the wild animals (needs a --features dev build): sh art/wild_look.sh fox deer ...   Give none for all of them on one sheet
if [ $# = 0 ]; then ./target/fast/Levi.exe --shot art/out/wild.bmp wild; set -- all; mv art/out/wild.bmp art/out/wild_all.bmp
else for n in "$@"; do ./target/fast/Levi.exe --shot art/out/wild_$n.bmp "wild $n" & done; wait; fi
python -c "
import sys
from PIL import Image
for n in sys.argv[1:]: Image.open(f'art/out/wild_{n}.bmp').convert('RGB').save(f'art/out/wild_{n}.png')" "$@"
