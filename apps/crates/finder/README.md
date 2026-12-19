# Finder

Gestionnaire de fichiers au style macOS Tahoe pour Hyprland, écrit avec rust-glass.

Lancement : `cargo run --release -p finder [dossier] [--view icons|list|columns]`

Fonctions : vues icônes, liste et colonnes, onglets, aperçu rapide (Espace), miniatures XDG, corbeille XDG avec restauration, glisser-déposer, renommer, dupliquer, alias, informations, barre des chemins, barre d'état, volumes montés.

Raccourcis : Ctrl+T / Ctrl+W onglets, Ctrl+Maj+G aller au dossier, Ctrl+I informations, Ctrl+D dupliquer, Ctrl+L alias, Ctrl+Retour arrière corbeille, Ctrl+[ et Ctrl+] historique.

Installation : `fish apps/install.fish`

Limites connues : l'identifiant de fenêtre Wayland n'est pas configurable dans rust-glass 0.4.0.
