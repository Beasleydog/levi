#!/bin/sh
# all of his clothes, in four parts at once, into assets/wear.pack
mkdir -p art/out; rm -f art/out/wear[1-4].pack
for k in 1 2 3 4; do PART=$k sh art/run.sh art/wardrobe.py | grep -v "^Levi" & done; wait
python - <<'P'
import struct
d = [open(f'art/out/wear{k}.pack', 'rb').read() for k in (1, 2, 3, 4)]
n = sum(struct.unpack('<I', x[4:8])[0] for x in d)
open('assets/wear.pack', 'wb').write(b'LEVI' + struct.pack('<I', n) + b''.join(x[8:] for x in d)); print(n, 'outfits', sum(map(len, d)) >> 10, 'KB')
P
