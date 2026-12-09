//! État de l'application et transitions : aucune I/O, testable directement.

use rummikub_core::partie::{Partie, VuePartie};

/// Ce que l'utilisateur demande, indépendamment de la touche utilisée
/// (la correspondance touche -> action vit dans `entrees`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Quitter,
}

/// L'application : la partie en cours et le joueur que l'humain incarne.
#[derive(Debug, Clone)]
pub struct App {
    pub partie: Partie,
    /// Identifiant du joueur humain : l'affichage part de sa vue
    pub id_humain: usize,
    /// Passe à vrai quand l'utilisateur demande à quitter
    pub quitter: bool,
}

impl App {
    /// Noms par défaut tant que l'écran de configuration n'existe pas
    fn noms_par_defaut() -> Vec<String> {
        vec!["Vous".to_string(), "Bot".to_string()]
    }

    /// Nouvelle partie à distribution aléatoire, l'humain joue en premier
    pub fn nouvelle() -> Self {
        let partie = Partie::nouvelle(Self::noms_par_defaut())
            .expect("2 joueurs est une configuration valide");
        Self::depuis_partie(partie, 0)
    }

    /// Nouvelle partie à distribution déterministe (rejeu, tests)
    pub fn nouvelle_avec_graine(graine: u64) -> Self {
        let partie = Partie::nouvelle_avec_graine(Self::noms_par_defaut(), graine)
            .expect("2 joueurs est une configuration valide");
        Self::depuis_partie(partie, 0)
    }

    pub fn depuis_partie(partie: Partie, id_humain: usize) -> Self {
        Self {
            partie,
            id_humain,
            quitter: false,
        }
    }

    /// La partie telle que l'humain a le droit de la voir
    pub fn vue(&self) -> VuePartie {
        self.partie
            .vue_pour(self.id_humain)
            .expect("l'identifiant humain fait partie de la partie")
    }

    pub fn appliquer(&mut self, action: Action) {
        match action {
            Action::Quitter => self.quitter = true,
        }
    }
}

#[cfg(test)]
mod tests;
