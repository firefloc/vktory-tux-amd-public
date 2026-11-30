#!/usr/bin/env bash
# Local launcher, environment overrides and isolated Windows save profiles.
set -euo pipefail
root=$(cd -- "$(dirname -- "$0")" && pwd)

usage() {
    cat <<'EOF'
./vktory.sh play [--manual|--auto] [DOSSIER_BIN]
                                      Lance le jeu avec le profil actif
                                      --manual désactive les appuis de démarrage
                                      --auto envoie Entrée jusqu’à l’arrivée en jeu
./vktory.sh env [list]                 Affiche les réglages persistants
./vktory.sh env set NOM VALEUR         Enregistre un réglage
./vktory.sh env unset NOM              Retire le réglage enregistré
./vktory.sh save [list]                Liste les profils et marque le profil actif
./vktory.sh save new NOM               Crée et sélectionne un profil vierge
./vktory.sh save use NOM               Sélectionne un profil existant
./vktory.sh save copy SOURCE COPIE     Copie un profil pour garder un point de reprise
./vktory.sh save import NOM DOSSIER    Copie un dossier de données PE existant

Configuration dans vktory.conf ou VKTORY_CONFIG. Réglages et profils hors dépôt,
sous VKTORY_DATA/vktory-tux-amd ou VKTORY_CONTROL_DIR si défini.
EOF
}

die() { printf '%s\n' "$*" >&2; exit 1; }
profile_name() { [[ $1 =~ ^[a-zA-Z0-9][a-zA-Z0-9._-]*$ ]] || die "Nom de profil invalide : $1"; }
env_name() {
    [[ $1 =~ ^[a-zA-Z_][a-zA-Z0-9_]*$ ]] || die "Nom de variable invalide : $1"
    case $1 in VKTORY_*|VICTORY_DATA_DIR|EXTRA_ENV) die "$1 relève de la configuration du lanceur.";; esac
}

case ${1:-help} in help|-h|--help) usage; exit 0;; esac
# shellcheck source=tools/lib.sh
. "$root/tools/lib.sh"
base_config=$(realpath -- "$VKTORY_CONFIG")
state=$(realpath -m -- "${VKTORY_CONTROL_DIR:-$VKTORY_DATA/vktory-tux-amd}")
case $state/ in "$root/"*) die 'Les profils et les données de jeu doivent être hors du dépôt.';; esac
profiles=$state/profiles
settings=$state/env
selected=$state/active
mkdir -p -- "$profiles"
active=default
if [[ -f $selected ]]; then read -r active < "$selected"; fi
profile_name "$active"

lock_state() {
    exec 9>"$state/lock"
    flock -n 9 || die 'Une session ou une opération sur les profils est en cours.'
}

copy_profile() {
    local from=$1 name=$2 temp
    profile_name "$name"
    [[ -d $from ]] || die "Dossier source introuvable : $from"
    [[ ! -e $profiles/$name && ! -L $profiles/$name ]] || die "Profil déjà présent : $name"
    from=$(realpath -- "$from")
    case $profiles/ in "$from/"*) die 'Le dossier source englobe le dossier des profils.';; esac
    temp=$(mktemp -d -- "$profiles/.copy.XXXXXX")
    if cp -a --reflink=auto -- "$from/." "$temp/"; then
        mv -T -- "$temp" "$profiles/$name"
    else
        die "Copie interrompue. Dossier temporaire : $temp"
    fi
}

case $1 in
    env)
        case ${2:-list} in
            list) [[ ! -f $settings ]] || cat -- "$settings";;
            set|unset)
                if [[ $2 = set ]]; then [[ $# = 4 ]] || die 'Usage : env set NOM VALEUR';
                else [[ $# = 3 ]] || die 'Usage : env unset NOM'; fi
                env_name "$3"
                [[ ${4:-} != *$'\n'* && ${4:-} != *$'\r'* ]] || die 'La valeur doit tenir sur une seule ligne.'
                lock_state
                temp=$(mktemp -- "$state/.env.XXXXXX")
                if [[ -f $settings ]]; then
                    while IFS= read -r line; do
                        if [[ ${line%%=*} != "$3" ]]; then printf '%s\n' "$line"; fi
                    done < "$settings" > "$temp"
                fi
                if [[ $2 = set ]]; then printf '%s=%s\n' "$3" "$4" >> "$temp"; fi
                mv -T -- "$temp" "$settings";;
            *) die 'Usage : env list|set|unset';;
        esac;;
    save)
        case ${2:-list} in
            list)
                printf 'Actif : %s\n' "$active"
                for dir in "$profiles"/*; do [[ ! -d $dir ]] || printf '  %s\n' "${dir##*/}"; done;;
            new|use)
                [[ $# = 3 ]] || die 'Usage : save new|use NOM'
                profile_name "$3"
                lock_state
                if [[ $2 = new ]]; then mkdir -- "$profiles/$3" || die "Profil déjà présent : $3"; fi
                [[ -d $profiles/$3 ]] || die "Profil inconnu : $3"
                temp=$(mktemp -- "$state/.active.XXXXXX")
                printf '%s\n' "$3" > "$temp"
                mv -T -- "$temp" "$selected";;
            copy)
                [[ $# = 4 ]] || die 'Usage : save copy SOURCE COPIE'
                profile_name "$3"
                lock_state
                copy_profile "$profiles/$3" "$4";;
            import)
                [[ $# = 4 ]] || die 'Usage : save import NOM DOSSIER'
                lock_state
                copy_profile "$4" "$3";;
            *) die 'Usage : save list|new|use|copy|import';;
        esac;;
    play)
        shift
        startup_keys=
        case ${1:-} in
            --manual) startup_keys=0; shift;;
            --auto) startup_keys=1; shift;;
        esac
        [[ $# -le 1 && ${1:-} != --* ]] || die 'Usage : play [--manual|--auto] [DOSSIER_BIN]'
        lock_state
        mkdir -p -- "$VKTORY_PREFIX"
        exec 8>"$VKTORY_PREFIX/.vktory-play.lock"
        flock -n 8 || die 'Ce préfixe Proton est déjà utilisé par un autre lancement.'
        if [[ -f $selected ]]; then read -r active < "$selected"; fi
        profile_name "$active"
        profile=$profiles/$active
        mkdir -p -- "$profile"
        conf=$(mktemp -- "$state/.play.XXXXXX")
        trap 'rm -f -- "$conf"' EXIT
        {
            printf 'source %q\n' "$base_config"
            if [[ -f $settings ]]; then
                while IFS= read -r line; do
                    key=${line%%=*}
                    env_name "$key"
                    printf 'export %s=%q\n' "$key" "${line#*=}"
                done < "$settings"
            fi
            if [[ -n $startup_keys ]]; then
                printf 'export AUTOPRESS=%s\n' "$startup_keys"
            else
                printf '%s\n' 'export AUTOPRESS=${AUTOPRESS:-0}'
            fi
            printf 'export VICTORY_DATA_DIR=%q\n' "Z:${profile//\//\\}"
        } > "$conf"
        printf 'Profil actif : %s\n' "$active"
        VKTORY_CONFIG=$conf "$root/tools/play.sh" "$@";;
    *) usage >&2; exit 1;;
esac
