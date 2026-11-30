# MyClips — périmètre validé le 25 novembre 2026

Application personnelle Ubuntu GNOME 46 / Wayland. Interface, stockage et logique en Rust ; extension GNOME JavaScript pour l'accès au presse-papiers et au raccourci global. Aucune communication réseau dans l'application.

Historique persistant de texte UTF-8 et images PNG/JPEG, recherche textuelle, favoris, déduplication et remontée de la dernière copie. Interface française GTK4, thème système, aperçu agrandi des images, flèches/Entrée/Échap. Super+Maj+V configurable. La sélection remet le contenu dans le presse-papiers ; l'utilisateur colle normalement.

Capture à l'ouverture de session via l'extension activée. Menu de barre supérieure, pause, suppression individuelle, effacement total confirmé. Respect des marqueurs de confidentialité connus ; aucune garantie de détection des mots de passe.

Limites réglables : 500 éléments et 200 Mio de contenus par défaut. Les favoris comptent et ne sont jamais évincés automatiquement. Un contenu trop gros est refusé ; la capture signale un blocage lorsque les favoris empêchent une insertion. La limite concerne les contenus, SQLite ajoute une petite surcharge. Pas d'OCR, de synchronisation, de fichiers copiés ou de collage simulé.

## Architecture retenue par le développeur

- Rust / GTK4 pour l'interface native ; SQLite pour transactions et persistance. Répertoire privé 0700 et base 0600. Les données sont locales mais non chiffrées.
- L'extension lance le binaire Rust avec des arguments fixes. Données binaires sur stdin ; protocole JSON sur stdout. Aucun contenu copié interpolé dans une commande shell.
- Le binaire propose une interface graphique et des commandes de capture / pont. SQLite arbitre les processus concurrents. Le pont transporte uniquement les demandes de restauration, l'état de capture et un témoin de présence.
- Activation / désactivation de l'extension nettoie signaux, temporisateurs et raccourcis. Les callbacks périmés sont ignorés.

## Analyse et plan de vérification

Projet initial vide, sans dépôt Git exploitable ni modifications utilisateur. Risque élevé de confidentialité et intégrité des données copiées. Pas de merge ni déploiement autorisés.

Tests de stockage : persistance, UTF-8, image binaire, doublons, ordre, limites quantité/octet, protection des favoris, rejet sans perte, pause, reprise, suppression, effacement, recherche et requêtes de restauration. Tests de protocole : données incorrectes, entrées bornées et erreurs explicites. Contrôles : cargo test, fmt, clippy, build, syntaxe JavaScript, compilation des schémas et démarrage GTK lorsque l'environnement le permet. Vérification manuelle GNOME obligatoire pour capture réelle, raccourci, cycle désactivation/réactivation et restauration texte/image.
