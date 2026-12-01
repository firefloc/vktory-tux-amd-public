# Sourced by the launchers. The kernel lock is shared by all checkouts and prefixes of this user.
# shellcheck shell=bash

vktory_lock_game() {
    local dir=/tmp/vktory-run-$UID inherited=${VKTORY_GAME_LOCK_FD:-}
    mkdir -m 700 -- "$dir" 2>/dev/null || true
    if [[ ! -d $dir || -L $dir || ! -O $dir || $(stat -c %a -- "$dir") != 700 ]]; then
        printf '%s\n' 'VKtory : répertoire de verrouillage inutilisable.' >&2
        return 75
    fi
    local path=$dir/vktory-game.lock
    if [[ $inherited =~ ^[0-9]+$ && /proc/$BASHPID/fd/$inherited -ef $path ]]; then
        flock -n "$inherited" && return 0
    else
        exec {VKTORY_GAME_LOCK_FD}>>"$path"
        if flock -n "$VKTORY_GAME_LOCK_FD"; then
            # While older launchers are still in use, recognize an already running Wine PE too.
            if python3 -B - <<'PY'
import os
from pathlib import Path

uid = os.getuid()
for process in Path('/proc').iterdir():
    if not process.name.isdecimal():
        continue
    try:
        if process.stat().st_uid != uid:
            continue
        executable = os.readlink(process / 'exe').rsplit('/', 1)[-1]
        if not (executable.startswith('wine') or executable == 'gdb'):
            continue
        argv = (process / 'cmdline').read_bytes().split(b'\0')
    except OSError:
        continue
    if b'--execute' in argv and any(
        name.replace(bytes([92]), b'/').rsplit(b'/', 1)[-1].lower() == b'victory.exe'
        and mode == b'run' for name, mode in zip(argv, argv[1:])
    ):
        raise SystemExit(0)
raise SystemExit(1)
PY
            then
                printf '%s\n' 'VKtory : un titre est déjà actif sous Wine.' >&2
                return 75
            fi
            export VKTORY_GAME_LOCK_FD
            return 0
        fi
    fi
    printf '%s\n' 'VKtory : un autre lancement est en cours sur ce poste.' >&2
    return 75
}

vktory_without_game_lock() {
    if [[ -n ${VKTORY_GAME_LOCK_FD:-} ]]; then
        "$@" {VKTORY_GAME_LOCK_FD}>&-
    else
        "$@"
    fi
}
