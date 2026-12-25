#!/bin/sh
# rebuilds the wild animals, four Blenders at once: sh art/wild.sh
k=0; for g in "bunny squirrel mouse frog" "raccoon skunk snake" "fox duck" "deer turkey"; do k=$((k+1)); (ONLY="$g" PART=$k sh art/run.sh art/wild.py) & done; wait
python - <<'P'
import struct
b=[open(f'art/out/wild{k}.pack','rb').read() for k in (1,2,3,4)]
open('assets/wild.pack','wb').write(b'LEVI'+struct.pack('<I',sum(struct.unpack_from('<I',x,4)[0] for x in b))+b''.join(x[8:] for x in b))
open('assets/wild.txt','w',newline='\n').write(''.join(open(f'art/out/wild{k}.txt').read() for k in (1,2,3,4))); print(sum(map(len,b))>>10,'KB')
P
