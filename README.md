# MyClips

Historique des **textes et images** pour **Ubuntu GNOME sous Wayland**. Application native en **Rust / GTK4**, extension GNOME légère pour le presse-papiers et le raccourci global.

L’installateur accepte GNOME 46 et 50. Les parcours principaux ont été vérifiés en session Wayland isolée sur **GNOME 46.0 et 50.1**.

- Recherche dans les textes complets, miniatures PNG/JPEG, aperçu agrandi.
- Favoris, déduplication, navigation au clavier et thème système.
- Stockage local persistant, pause, suppression et effacement total confirmé.
- Par défaut : 500 éléments / 200 Mio de contenus, réglables dans la fenêtre.
- Super+Maj+V ouvre l'historique ; Entrée recopie, puis collez normalement.

## Aperçu de l’interface

| Historique avec une miniature et un favori | Recherche dans les textes copiés |
| --- | --- |
| ![Fenêtre MyClips avec une miniature, trois textes et un favori](docs/images/myclips-historique.png) | ![Fenêtre MyClips filtrée par le mot maquettes](docs/images/myclips-recherche.png) |

## Compiler

Installer Rust et les dépendances de développement Ubuntu :

```bash
sudo apt install build-essential pkg-config libgtk-4-dev
# Rust : https://rust-lang.org/tools/install/
cargo build --locked
cargo run --locked
```

La fenêtre fonctionne sans l'extension, mais la capture et la restauration nécessitent cette dernière. Elle indique explicitement la déconnexion.

## Installer pour votre utilisateur

```bash
bash scripts/install.sh
```

L'installation compile le binaire, copie l'extension dans le répertoire utilisateur et crée le lanceur d'application. Après une première installation, déconnectez/reconnectez la session Wayland puis activez :

```bash
gnome-extensions enable myclips@local.ismael
```

L'extension démarre ensuite avec la session. Son menu donne accès à l'application, à la pause et aux préférences du raccourci. Pour arrêter la capture :

```bash
gnome-extensions disable myclips@local.ismael
```

## Confidentialité et limites

Les contenus sont conservés dans `$XDG_DATA_HOME/myclips/history.db` ou `~/.local/share/myclips/history.db`. Répertoire privé (0700), base privée (0600). Aucun réseau ; les contenus ne sont **pas chiffrés**. La pause persiste après redémarrage.

Les marqueurs de secret connus sont exclus avant lecture, sans garantie de reconnaître les mots de passe provenant d'applications qui ne les émettent pas. Utilisez la pause pour les contenus sensibles. Effacer l'historique ne vide pas le presse-papiers système et ne garantit pas un effacement physique des blocs d'un SSD ou des sauvegardes.

Les limites portent sur les contenus ; SQLite ajoute une surcharge. Les favoris comptent dans les limites mais ne sont pas évincés automatiquement. Si les favoris empêchent l'ajout, le blocage est affiché ; la capture reprend pour les nouvelles copies après libération d'espace ou augmentation des limites. Une copie de plus de 200 Mio est refusée. Seuls texte brut UTF-8 et images PNG/JPEG sont pris en charge, sans OCR ni synchronisation.

La fenêtre attend la confirmation de GNOME avant de se fermer après une recopie. Une copie qui change avant la fin de sa lecture peut être manquée. L’extension nécessite GNOME Shell.

## Vérification et structure

```bash
bash scripts/check.sh
```

Tests réels du bureau : [docs/manual-tests.md](docs/manual-tests.md).

`src/store.rs` : transactions SQLite et règles métier ; `src/ui.rs` : interface Rust ; `src/main.rs` : protocole CLI ; `extension/` : intégration GNOME ; `tests/` : vérification du stockage et du protocole. Le [périmètre et les choix techniques](docs/design.md) décrivent le comportement validé.
