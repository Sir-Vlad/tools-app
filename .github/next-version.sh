#!/bin/bash
# Il prossimo tag. I tag esistenti arrivano da stdin, uno per riga.
#   next-version.sh prerelease major|minor|patch   -> v0.2.0-rc.1
#   next-version.sh master                         -> v0.2.0, dall'ultima rc
#   next-version.sh test
set -euo pipefail

highest() { sort -V | tail -n 1; }

next() {
  local branch=$1 level=${2:-} tags stable candidate target major minor patch count
  tags=$(cat)
  stable=$(grep -xE 'v[0-9]+\.[0-9]+\.[0-9]+' <<<"$tags" | highest || true)
  stable=${stable:-v0.0.0}
  # la versione in preparazione: quella dell'ultima rc, se non è già uscita
  candidate=$(grep -xE 'v[0-9]+\.[0-9]+\.[0-9]+-rc\.[0-9]+' <<<"$tags" | sed 's/-rc\..*//' | highest || true)
  target=$(printf '%s\n' "$stable" "$candidate" | highest)

  if [ "$branch" = master ]; then
    [ "$target" != "$stable" ] || { echo "nessuna rc dopo $stable" >&2; return 1; }
    echo "$target"
    return
  fi

  IFS=. read -r major minor patch <<<"${stable#v}"
  case $level in
    major) candidate=v$((major + 1)).0.0 ;;
    minor) candidate=v$major.$((minor + 1)).0 ;;
    patch) candidate=v$major.$minor.$((patch + 1)) ;;
    *) echo "livello non valido: '$level'" >&2; return 1 ;;
  esac
  # vince il livello più alto tra le pull request dopo l'ultima release
  target=$(printf '%s\n' "$target" "$candidate" | highest)
  count=$(sed -n "s/^${target//./\\.}-rc\.\([0-9]*\)$/\1/p" <<<"$tags" | sort -n | tail -n 1)
  echo "$target-rc.$((${count:-0} + 1))"
}

check() {
  local expected=$1 actual
  actual=$(printf '%s\n' ${3:-} | next $2 2>/dev/null) || actual=errore
  [ "$actual" = "$expected" ] || { echo "'$2' con '${3:-}': $actual, atteso $expected" >&2; exit 1; }
}

if [ "${1:-}" = test ]; then
  check v0.1.0-rc.1 'prerelease minor'
  check v0.1.0-rc.2 'prerelease patch' 'v0.1.0-rc.1'
  check v0.1.1-rc.1 'prerelease patch' 'v0.1.0-rc.1 v0.1.0'
  check v0.2.0-rc.1 'prerelease minor' 'v0.1.0 v0.1.1-rc.1'
  check v1.0.0-rc.1 'prerelease major' 'v0.9.0 v0.10.0-rc.2'
  check v0.1.1-rc.11 'prerelease patch' 'v0.1.0 v0.1.1-rc.9 v0.1.1-rc.10'
  check v0.10.1-rc.1 'prerelease patch' 'v0.9.0 v0.10.0'
  check errore 'prerelease' 'v0.1.0'
  check v0.2.0 'master' 'v0.1.0 v0.1.1-rc.1 v0.2.0-rc.1 v0.2.0-rc.2'
  check errore 'master' 'v0.1.0-rc.1 v0.1.0'
  check errore 'master'
  echo ok
else
  next "$@"
fi
