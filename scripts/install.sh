#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
case "${1:-}" in
    '') build=true ;;
    --prebuilt) build=false ;;
    *) echo 'Usage : bash scripts/install.sh [--prebuilt]' >&2; exit 1 ;;
esac
if (( $# > 1 )); then
    echo 'Usage : bash scripts/install.sh [--prebuilt]' >&2
    exit 1
fi
command -v glib-compile-schemas >/dev/null
version=$(gnome-shell --version)
if [[ "$version" != 'GNOME Shell 46.'* && "$version" != 'GNOME Shell 50.'* ]]; then
    echo "Versions ciblées : GNOME 46 et 50. Version détectée : $version" >&2
    exit 1
fi
binary=target/release/myclips
if "$build"; then
    command -v cargo >/dev/null || { echo 'Installez Rust : https://rust-lang.org/tools/install/' >&2; exit 1; }
    cargo build --release --locked
    binary="${CARGO_TARGET_DIR:-target}/release/myclips"
fi
if [[ ! -x "$binary" ]]; then
    echo "Binaire MyClips introuvable : $binary" >&2
    exit 1
fi
data_dir="${XDG_DATA_HOME:-$HOME/.local/share}"
extension_dir="$data_dir/gnome-shell/extensions/myclips@local.ismael"
install -d "$HOME/.local/bin" "$data_dir/applications" "$extension_dir/schemas"
install -m 755 "$binary" "$HOME/.local/bin/myclips"
install -m 644 extension/extension.js extension/capture-policy.js extension/prefs.js extension/metadata.json "$extension_dir/"
install -m 644 extension/schemas/*.xml "$extension_dir/schemas/"
glib-compile-schemas --strict "$extension_dir/schemas"
MYCLIPS_DESKTOP_DIR="$data_dir/applications" python3 - <<'PY'
import os,pathlib
binary=str(pathlib.Path.home()/'.local/bin/myclips')
escaped=binary.replace('\\','\\\\').replace('"','\\"').replace('`','\\`').replace('$','\\$').replace('%','%%')
target=pathlib.Path(os.environ['MYCLIPS_DESKTOP_DIR'])/'io.github.ismael.MyClips.desktop'
target.write_text('[Desktop Entry]\nType=Application\nName=MyClips\nComment=Historique local du presse-papiers\nExec="'+escaped+'"\nIcon=edit-paste\nTerminal=false\nCategories=Utility;GTK;\nStartupWMClass=io.github.ismael.MyClips\n',encoding='utf-8')
PY
echo 'MyClips est installé pour cet utilisateur.'
echo 'Sous Wayland, déconnectez puis reconnectez la session pour découvrir une nouvelle extension.'
echo 'Activez ensuite : gnome-extensions enable myclips@local.ismael'
echo 'L’extension activée démarrera automatiquement à chaque ouverture de session.'
