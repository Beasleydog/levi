#!/bin/sh
# sh server/deploy.sh : puts the page and the server on levi.samschneider.dev. The app itself goes out through GitHub: see .github/workflows/release.yml
# LEVI_KEY is the ssh key; the default is where it lives on Sam's computer. The key never leaves this machine.
set -eu
cd "$(dirname "$0")/.."
KEY=${LEVI_KEY:-../../remoteserverstuff/oracle.key}; TO=ubuntu@129.213.114.218
S="-o BatchMode=yes -o StrictHostKeyChecking=yes -i $KEY"
node --check server/server.js; node --check server/pics.js
(cd server && npm ci --omit=dev --ignore-scripts --no-audit --no-fund >/dev/null)
mkdir -p art/out; tar -cf art/out/deploy.tar server/server.js server/pics.js server/sam.html server/package.json server/package-lock.json server/node_modules server/levi.service site
at=$(ssh $S $TO 'umask 077; mkdir -p ~/.cache; mktemp -d ~/.cache/levi-deploy.XXXXXXXX')
case "$at" in /home/ubuntu/.cache/levi-deploy.*) ;; *) echo "no room to unpack"; exit 1;; esac
scp -q $S art/out/deploy.tar "$TO:$at/app.tar"
ssh $S $TO "sh -s $at" <<'R'
set -eu
at=$1; node=/home/ubuntu/.nvm/versions/node/v22.20.0/bin/node; d=/home/ubuntu/levi
trap 'rm -rf "$at"' EXIT
mkdir "$at/new"; tar -xf "$at/app.tar" -C "$at/new"
$node --check "$at/new/server/server.js"; test -f "$at/new/site/index.html"
mkdir -p "$d/files" "$d/data"; chmod 700 "$d/data"
rm -rf "$d/app.old"; [ -d "$d/app" ] && mv "$d/app" "$d/app.old"; mv "$at/new" "$d/app"
cmp -s "$d/app/server/levi.service" /etc/systemd/system/levi.service || { sudo -n install -m 644 "$d/app/server/levi.service" /etc/systemd/system/levi.service; sudo -n systemctl daemon-reload; }
sudo -n systemctl enable -q levi.service; sudo -n systemctl restart levi.service
for i in 1 2 3 4 5 6 7 8 9 10; do sleep 1; curl -fsS http://127.0.0.1:3219/health >/dev/null 2>&1 && { echo "it's up"; exit 0; }; done
echo "it didn't start: putting the old one back"; sudo -n journalctl -u levi.service -n 30 --no-pager
[ -d "$d/app.old" ] && { rm -rf "$d/app"; mv "$d/app.old" "$d/app"; sudo -n systemctl restart levi.service; }
exit 1
R
