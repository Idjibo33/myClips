# Vérification sous GNOME Wayland

Pour la recette complète, utiliser une session GNOME Wayland avec l’extension installée et activée.

## Résultats du 30 novembre 2026

Sous GNOME 50.1 dans une session Wayland isolée, le raccourci global a ouvert MyClips. Le texte Unicode et le PNG ont été capturés et recopiés avec Entrée depuis le champ de recherche. Les données du presse-papiers après recopie étaient identiques aux données de test. La pause et le cycle de désactivation puis de réactivation ont aussi été vérifiés. Le texte proposé par un client Wayland a été capturé en l’absence du marqueur `x-kde-passwordManagerHint` et ignoré en sa présence. Le test graphique GTK a validé le rendu de l’historique dans un affichage virtuel séparé.

La recette avec XWayland actif a confirmé la capture du texte Unicode depuis un client X11. L’offre confidentielle est restée absente de l’historique après la fermeture du client Wayland, même quand Mutter a conservé le texte en mémoire sans son marqueur.

Dans une session GNOME 50.1 isolée, le passage au mode `unlock-dialog` a désactivé l’extension. Le binaire de test a reçu les copies effectuées avant et après ce mode. La copie réalisée pendant ce mode ne lui est pas parvenue.

KeePassXC 2.7.10, avec un coffre fictif dans la session GNOME 50.1 isolée, a émis le marqueur `x-kde-passwordManagerHint`. Le binaire témoin a reçu le texte ordinaire copié avant et après l’essai. Il n’a reçu le mot de passe fictif ni à la copie ni après la fermeture de KeePassXC.

L’installation utilisateur a compilé le binaire en mode release et installé le lanceur, l’extension et son schéma. Le binaire installé a conservé l’historique et l’état de la pause entre plusieurs processus sur une base de test. La découverte de l’extension dans la session ordinaire nécessite une reconnexion.

Sous Ubuntu 24.04 dans un conteneur Wayland isolé avec GNOME 46.0, le raccourci a ouvert la fenêtre GTK. Après mise au premier plan, Entrée a recopié le PNG à l’identique. La base SQLite du binaire release a confirmé les captures Unicode et PNG, la confirmation de recopie et l’exclusion des offres confidentielles simulées et des copies en mode verrouillé.

La recette en session ordinaire reste à effectuer sur GNOME 50.1 et 46, notamment le verrouillage depuis l’interface et la persistance après reconnexion. La capture XWayland reste à tester sur GNOME 46.

## Recette

1. Copier un texte Unicode dans une application Wayland. Ouvrir MyClips depuis le menu et Super+Maj+V. Le texte apparaît une seule fois. Copier depuis une application XWayland et vérifier également.
2. Copier une image depuis une application qui offre image/png ou image/jpeg, puis vérifier miniature et aperçu agrandi. Sélectionner l'image, attendre la fermeture de la fenêtre et coller dans un éditeur d'images.
3. Rechercher un texte après le 240e caractère, naviguer avec les flèches, Entrée pour recopier, puis Ctrl+V dans une autre application. Échap ferme la fenêtre. Le texte copié doit être identique à l'original.
4. Copier A, puis B, puis A : deux éléments ; A en tête. Épingler A, répéter : il reste favori.
5. Pause depuis la fenêtre puis depuis le menu : aucune nouvelle entrée pendant la pause, y compris un changement du presse-papiers à proximité du clic. Reprendre puis copier un nouveau contenu.
6. Limiter à deux éléments ; vérifier l'éviction du plus ancien non favori. Épingler les deux, copier un troisième : blocage visible, aucune perte. Supprimer un favori puis copier : reprise.
7. Réduire la limite en dessous du volume des favoris : refus explicite, limites et historique inchangés. Copier une image plus grosse que la limite : refus, pas d'éviction.
8. Effacement total : annuler laisse l'historique intact ; confirmer supprime textes, images et favoris, y compris la demande de restauration en attente. Le presse-papiers actuel n'est pas effacé.
9. Fermer, rouvrir et redémarrer la session : historique et pause conservés ; capture disponible après activation de l'extension.
10. Désactiver/réactiver l'extension plusieurs fois : un seul menu et un seul raccourci, pas de capture une fois désactivée. La fenêtre indique la déconnexion après cinq secondes.
11. Dans les préférences, cliquer sur « Modifier le raccourci… », appuyer sur la combinaison et vérifier les touches affichées avant de cliquer sur « Appliquer ». Tester Échap, le retour au raccourci par défaut et le signalement d’un conflit dans GNOME.
12. Copier depuis un gestionnaire de mots de passe émettant `x-kde-passwordManagerHint`. Vérifier l’absence de capture à la copie et après fermeture du gestionnaire. Copier ensuite un texte ordinaire pour vérifier que la capture reprend. Les applications sans marqueur ne peuvent pas être identifiées automatiquement. Vérifier l’absence de capture pendant le verrouillage de session.
13. Vérifier thème clair/sombre, petite fenêtre, longs textes sans espace, historique vide, filtre sans résultat et gros historique. Les boutons étoile, suppression et aperçu ne doivent pas restaurer accidentellement le contenu.

Limites connues : un changement de presse-papiers plus rapide que la lecture asynchrone peut être manqué. Le transfert d'une restauration utilise un pont interrogé toutes les secondes ; la fenêtre attend son accusé de réception avant de se fermer. Formats de fichiers/HTML seuls et OCR exclus.
