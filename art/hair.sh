#!/bin/sh
# pictures of him shaved, trimmed, fluffy and as a mop (needs a --features dev build): sh art/hair.sh [look|face]
for n in 0 85 170 255; do LEVI_HAIR=$n ./target/fast/Levi.exe --shot art/out/hair_$n.bmp ${1:-look} & done; wait
python -c "
from PIL import Image
i=[Image.open(f'art/out/hair_{n}.bmp').convert('RGB') for n in (0,85,170,255)]
w,h=i[0].size; o=Image.new('RGB',(w*2,h*2))
for k,p in enumerate(i): o.paste(p,(k%2*w,k//2*h))
o.thumbnail((2000,2000)); o.save('art/out/hair.png'); print(o.size)"
