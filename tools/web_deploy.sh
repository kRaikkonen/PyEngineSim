#!/bin/bash
# Puts web/dist on Cloudflare Pages.  Runs in WSL, where wrangler is signed in:
#   MSYS_NO_PATHCONV=1 wsl.exe -d Ubuntu-22.04 -u leo -- bash /mnt/d/EngineSim/engine-sim-community-edition/engine-sim-py/tools/web_deploy.sh
set -e
export PATH=/home/leo/.nvm/versions/node/v20.20.2/bin:/usr/bin:/bin
W=/home/leo/tools/wrangler3/node_modules/.bin/wrangler NAME=enginesim
cd "$(dirname "$0")/../web"
$W pages project list 2>/dev/null | grep -qw "$NAME" || $W pages project create "$NAME" --production-branch main
$W pages deploy dist --project-name "$NAME" --branch main --commit-dirty=true --commit-message "web app"
$W pages project list | grep -w "$NAME"
