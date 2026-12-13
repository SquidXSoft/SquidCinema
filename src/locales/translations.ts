import type { Language } from "../app/types";

const messages = {
  en: {
    eyebrow: "YOUR PERSONAL MEDIA UNIVERSE", title: "Who's watching?", subtitle: "Choose a profile to continue to SquidCinema.", addProfile: "Add profile", administrator: "Administrator", standard: "Standard", child: "Child", createTitle: "Create a profile", name: "Profile name", profileType: "Profile type", cancel: "Cancel", create: "Create profile", empty: "No profiles yet", emptyHint: "Create your first profile to get started.", settings: "Settings", home: "Home", explore: "Explore", continue: "Continue watching", watchlist: "Watchlist", movies: "Movies", shows: "TV Shows", music: "Music", videos: "Videos", collections: "Collections", statistics: "Statistics", profiles: "Profiles", welcome: "Welcome back", dashboardHint: "Your media universe is ready to take shape.", libraryEmpty: "Your library is waiting", libraryHint: "Add local folders to start building your collection.", addFolder: "Add media folder", language: "Language", switchProfile: "Switch profile", signOut: "Back to profiles", foundation: "Foundation build", version: "Version 0.1.0"
  },
  fr: {
    eyebrow: "VOTRE UNIVERS MULTIMÉDIA PERSONNEL", title: "Qui regarde ?", subtitle: "Choisissez un profil pour continuer vers SquidCinema.", addProfile: "Ajouter un profil", administrator: "Administrateur", standard: "Standard", child: "Enfant", createTitle: "Créer un profil", name: "Nom du profil", profileType: "Type de profil", cancel: "Annuler", create: "Créer le profil", empty: "Aucun profil pour le moment", emptyHint: "Créez votre premier profil pour commencer.", settings: "Paramètres", home: "Accueil", explore: "Explorer", continue: "Reprendre le visionnement", watchlist: "À regarder", movies: "Films", shows: "Séries", music: "Musique", videos: "Vidéos", collections: "Collections", statistics: "Statistiques", profiles: "Profils", welcome: "Bon retour", dashboardHint: "Votre univers multimédia ne demande qu'à prendre forme.", libraryEmpty: "Votre bibliothèque vous attend", libraryHint: "Ajoutez des dossiers locaux pour commencer votre collection.", addFolder: "Ajouter un dossier média", language: "Langue", switchProfile: "Changer de profil", signOut: "Retour aux profils", foundation: "Version fondation", version: "Version 0.1.0"
  }
} as const;

export function t(language: Language) {
  return messages[language];
}
