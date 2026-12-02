# MyClips

MyClips garde un historique local des textes et images copiés sous Ubuntu GNOME Wayland. Ouvrez l’historique avec **Super+Maj+V**, recherchez une copie, puis appuyez sur **Entrée** pour la remettre dans le presse-papiers.

## Télécharger et installer

**Configuration vérifiée** — Ubuntu x86-64 sous Wayland, avec GNOME Shell 46.0 ou 50.1. L’archive contient le binaire Rust et l’extension GNOME. L’installation se fait dans votre profil et ne demande ni Cargo ni privilèges administrateur.

1. Ouvrez la [dernière version stable](https://github.com/Idjibo33/myClips/releases/latest). Téléchargez `myclips-linux-x86_64.tar.gz` et `myclips-linux-x86_64.tar.gz.sha256` dans le même dossier. Le dépôt est privé et l’accès aux téléchargements nécessite un compte GitHub autorisé.
2. Depuis ce dossier, vérifiez et installez l’archive.

   ```bash
   sha256sum -c myclips-linux-x86_64.tar.gz.sha256
   tar -xzf myclips-linux-x86_64.tar.gz
   cd myclips-linux-x86_64
   bash scripts/install.sh --prebuilt
   ```

3. À la première installation, déconnectez-vous de GNOME puis reconnectez-vous. Activez ensuite l’extension.

   ```bash
   gnome-extensions enable myclips@local.ismael
   ```

4. Copiez un nouveau texte et ouvrez **MyClips** depuis le menu des applications ou avec **Super+Maj+V**.

Les **versions de test** sont signalées comme préversions sur la [page des versions](https://github.com/Idjibo33/myClips/releases). Le même installateur permet de passer d’une version à l’autre. L’historique est conservé dans un dossier distinct.

## Utiliser MyClips

- Recherchez dans le texte complet et utilisez les flèches pour parcourir les résultats. **Entrée** recopie l’élément dans le presse-papiers. Collez-le ensuite dans l’application de votre choix.
- Gardez une copie avec l’étoile. Les images PNG et JPEG ont une miniature et un aperçu agrandi.
- Le menu MyClips de la fenêtre donne accès aux limites de stockage et à l’effacement avec confirmation. La capture peut être mise en pause depuis la fenêtre ou la barre GNOME.
- Pour changer le raccourci, ouvrez ses préférences depuis le menu MyClips de la barre GNOME, cliquez sur **Modifier le raccourci…**, appuyez sur la combinaison et confirmez.

![Historique MyClips avec une miniature et un favori](docs/images/myclips-historique.png)

Si la fenêtre indique **Extension GNOME déconnectée**, vérifiez son état avec `gnome-extensions info myclips@local.ismael`. Si GNOME ne trouve pas l’extension après installation, reconnectez-vous à la session Wayland.

## Confidentialité et limites

L’historique est stocké dans `$XDG_DATA_HOME/myclips/history.db` ou `~/.local/share/myclips/history.db`. La base est locale, privée et non chiffrée. Les marqueurs de confidentialité connus sont filtrés. Mettez la capture en pause pour les applications qui n’émettent pas de marqueur.

Les limites par défaut sont de 500 éléments et 200 Mio de contenu. Les favoris comptent dans ces limites et restent protégés de l’éviction automatique. Effacer l’historique laisse le presse-papiers système en place.

## Développer et vérifier

```bash
sudo apt install build-essential pkg-config libgtk-4-dev nodejs
cargo build --locked
bash scripts/check.sh
bash scripts/install.sh
```

Installez [Rust](https://rustup.rs/) avec `rustfmt` et `clippy` pour exécuter les contrôles. L’interface GTK et le stockage SQLite se trouvent dans `src/`. L’extension et les préférences du raccourci se trouvent dans `extension/`. Les tests Rust et JavaScript sont dans `tests/`. [Architecture et périmètre](docs/design.md) · [Recette GNOME](docs/manual-tests.md)

## Publier une version

| Destination de la PR | Publication GitHub |
| --- | --- |
| `main` | Version stable après chaque fusion, tag de la forme `v0.1.0+pr.12` |
| `develop` | Préversion après **Squash and merge**, tag de la forme `v0.1.0-test.12` |

Le [workflow de release](.github/workflows/release.yml) vérifie la PR associée au commit et publie après validation du build. Les PR ouvertes ou mises à jour exécutent les contrôles et produisent un artefact Actions. Utilisez **Squash and merge** pour `develop`. Le workflow écarte les fusions à plusieurs parents et les mises à jour avec plusieurs commits. GitHub ne distingue pas de façon fiable un squash d’un rebase à un seul commit dans ces données.

Pour initialiser le canal de test, créez `develop` depuis `main` une fois le workflow fusionné, afin que les deux branches contiennent la configuration Actions.
