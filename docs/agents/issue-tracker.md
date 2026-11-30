# Suivi des tâches

Les tâches et spécifications MyClips sont des fichiers Markdown sous `.scratch/<sujet>/`.

- Écrire la spécification dans `spec.md`.
- Créer un fichier `issues/<NN>-<titre>.md` par tâche en numérotant à partir de `01`.
- Indiquer le statut dans une ligne `Status:` et les dépendances dans une ligne `Blocked by:`.
- Ajouter les échanges à la fin de la tâche sous `## Comments`.

Pour `wayfinder`, utiliser `map.md` et créer un fichier par décision sous `issues/`. Indiquer le type avec `Type:`. Traiter le premier ticket libre dont toutes les dépendances sont résolues. Inscrire `Status: claimed` au démarrage, puis `Status: resolved` après avoir ajouté la réponse sous `## Answer`. Reporter la conclusion et le lien dans `map.md`.
