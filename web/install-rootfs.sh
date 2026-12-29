#!/bin/sh
# Install in a staging tree only, before mkfs.erofs. Never invoke on a live root.
set -eu
test "$1" = /base
test -f "$1/usr/bin/catplay_c2a"
init="$1/etc/init.d/catplay"
test "$(grep -c '^    start)$' "$init")" = 1
if grep -q aurora-web "$init"; then exit 1; fi
install -m 0755 "$2" "$1/usr/bin/aurora-web"
sed -i '/^    start)$/a\        /usr/bin/aurora-web </dev/null >/dev/null 2>\&1 \&' "$init"
sh -n "$init"
grep -F '/usr/bin/aurora-web </dev/null >/dev/null 2>&1 &' "$init"
touch -d @1302044400 "$init" "$1/usr/bin/aurora-web" "$1/usr/bin" "$1/etc/init.d"
