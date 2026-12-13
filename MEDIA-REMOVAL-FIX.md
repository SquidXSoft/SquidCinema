# SquidCinema — correctif suppression des médias

Ce correctif rétablit une action de suppression explicite dans chaque carte média (Accueil,
Explorer, Films, Séries, Musique, Vidéos et Watchlist).

Le bouton ouvre maintenant une fenêtre SquidCinema avec trois choix :
- **Retirer de SquidCinema** : supprime l'entrée de la bibliothèque et conserve le fichier original.
- **Supprimer aussi le fichier** : demande une confirmation supplémentaire avant la suppression définitive du fichier sur le disque.
- **Annuler** : ne modifie rien.

La commande Rust `remove_media` était déjà présente et enregistrée dans le handler Tauri du ZIP fourni.
Elle reste utilisée; les relations SQLite associées au média sont nettoyées par les clés étrangères
`ON DELETE CASCADE` (watchlist, progression, collections, miniatures et suggestion du jour).

Fichiers modifiés :
- `src/app/App.tsx` : choix de suppression explicites et confirmation destructive.
- `src/styles/global.css` : styles de la fenêtre et de l'action destructive.

Aucune compilation n'a été exécutée dans cet environnement (dépendances non installées).
