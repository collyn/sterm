#!/usr/bin/env bash
# Runs the release sterm on a private virtual display with a throwaway HOME and a scratch git
# repo, so UI can be checked by screenshot without touching the real desktop or settings.
#   script/xvfb-ui/run.sh start   - start Xvfb :99 and sterm (needs target/release/sterm)
#   script/xvfb-ui/run.sh shot F  - save a PNG of the virtual screen to F
#   script/xvfb-ui/run.sh move X Y | click X Y - move or click the pointer
#   script/xvfb-ui/run.sh stop    - kill both
# Needs Xvfb, xwd and python3 with Pillow and python-xlib.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
fake_home=/tmp/sterm-home
case "${1:-}" in
start)
  pgrep -x Xvfb >/dev/null || { Xvfb :99 -screen 0 1600x900x24 >/dev/null 2>&1 & sleep 2; }
  if [ ! -d "$fake_home/.git" ]; then
    mkdir -p "$fake_home" && cd "$fake_home"
    git init -q && git fetch -q "$repo" HEAD && git reset -q --hard FETCH_HEAD
    printf '.config/\n.local/\n.cache/\n' >.git/info/exclude
    git checkout -q -b dev-test
    echo x >>AGENTS.md; echo hello >newfile.txt
  fi
  cd "$fake_home"
  DISPLAY=:99 HOME=$fake_home XDG_CONFIG_HOME=$fake_home/.config XDG_DATA_HOME=$fake_home/.local/share \
    XDG_STATE_HOME=$fake_home/.local/state setsid nohup "$repo/target/release/sterm" >/dev/null 2>&1 &
  ;;
shot) python3 "$here/shot.py" "$2" ;;
move | click) python3 "$here/xin.py" "$@" ;;
stop)
  for p in $(pgrep -x sterm); do
    tr '\0' '\n' <"/proc/$p/environ" 2>/dev/null | grep -q "^HOME=$fake_home\$" && kill "$p" || true
  done
  pkill Xvfb || true
  ;;
*) sed -n 2,9p "$0" ;;
esac
