//! État de l'application et transitions : aucune I/O, testable directement.
//! Seul le tour des IA passe par un thread (voir `adversaires::lancer_tour`),
//! relevé sans blocage par `avancer`.

use crate::adversaires::{self, Adversaire, TourJoue, nom_tuile};
use rummikub_core::partie::{Partie, VuePartie};
use std::sync::mpsc::{Receiver, TryRecvError};

/// Ce que l'utilisateur demande, indépendamment de la touche utilisée
/// (la correspondance touche -> action vit dans `entrees`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Quitter,
    Piocher,
    /// Relance une partie avec les mêmes joueurs (depuis l'écran de fin)
    NouvellePartie,
}

/// Qui occupe une place à la table. Plusieurs humains sur le même terminal
/// viendront plus tard : le modèle le permet déjà.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Siege {
    Humain,
    Ia(Adversaire),
}

/// Issue d'une partie terminée
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Issue {
    /// Identifiant du gagnant (main vide, ou plus faible valeur au blocage)
    Victoire(usize),
    /// Blocage avec égalité des valeurs de main
    Nulle,
}

/// Le résultat affiché à la fin : l'issue et la valeur de la main de chaque
/// joueur (en fin de partie, les mains sont révélées pour le décompte)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinDePartie {
    pub issue: Issue,
    pub valeurs_mains: Vec<(String, u32)>,
}

type CalculIa = Receiver<Result<TourJoue, String>>;

/// L'application : la partie en cours, qui joue à quelle place, et ce que
/// l'interface affiche autour (journal, message).
#[derive(Debug)]
pub struct App {
    pub partie: Partie,
    pub sieges: Vec<Siege>,
    /// Identifiant du joueur humain : l'affichage part de sa vue
    pub id_humain: usize,
    /// Passe à vrai quand l'utilisateur demande à quitter
    pub quitter: bool,
    /// Historique des coups, du plus ancien au plus récent
    pub journal: Vec<String>,
    /// Message ponctuel pour l'humain (coup refusé, etc.)
    pub message: Option<String>,
    /// Une erreur d'IA arrête la partie : on l'affiche plutôt que de relancer
    pub erreur_ia: Option<String>,
    /// Tour d'IA en cours de calcul dans un thread
    calcul: Option<CalculIa>,
}

impl App {
    /// Configuration par défaut tant que l'écran de configuration n'existe
    /// pas : l'humain contre le bot heuristique
    fn configuration_par_defaut() -> (Vec<String>, Vec<Siege>) {
        (
            vec!["Vous".to_string(), "Bot".to_string()],
            vec![Siege::Humain, Siege::Ia(Adversaire::Heuristique)],
        )
    }

    /// Nouvelle partie à distribution aléatoire, l'humain joue en premier
    pub fn nouvelle() -> Self {
        let (noms, sieges) = Self::configuration_par_defaut();
        let partie = Partie::nouvelle(noms).expect("2 joueurs est une configuration valide");
        Self::depuis_partie(partie, sieges)
    }

    /// Nouvelle partie à distribution déterministe (rejeu, tests)
    pub fn nouvelle_avec_graine(graine: u64) -> Self {
        let (noms, sieges) = Self::configuration_par_defaut();
        let partie = Partie::nouvelle_avec_graine(noms, graine)
            .expect("2 joueurs est une configuration valide");
        Self::depuis_partie(partie, sieges)
    }

    /// Une partie déjà préparée, avec un siège par joueur. Exactement un
    /// siège doit être humain.
    pub fn depuis_partie(partie: Partie, sieges: Vec<Siege>) -> Self {
        assert_eq!(partie.joueurs.len(), sieges.len(), "un siège par joueur");
        let id_humain = sieges
            .iter()
            .position(|siege| *siege == Siege::Humain)
            .expect("un siège humain est requis");
        Self {
            partie,
            sieges,
            id_humain,
            quitter: false,
            journal: Vec::new(),
            message: None,
            erreur_ia: None,
            calcul: None,
        }
    }

    /// La partie telle que l'humain a le droit de la voir
    pub fn vue(&self) -> VuePartie {
        self.partie
            .vue_pour(self.id_humain)
            .expect("l'identifiant humain fait partie de la partie")
    }

    /// Le résultat si la partie est finie : main vide ou blocage
    pub fn fin_de_partie(&self) -> Option<FinDePartie> {
        let issue = match self.partie.gagnant() {
            Some(id) => Issue::Victoire(id),
            None if self.partie.est_terminee() => Issue::Nulle,
            None => return None,
        };
        let valeurs_mains = self
            .partie
            .joueurs
            .iter()
            .map(|joueur| {
                let valeur = joueur.main.iter().map(|t| t.valeur_points() as u32).sum();
                (joueur.nom.clone(), valeur)
            })
            .collect();
        Some(FinDePartie {
            issue,
            valeurs_mains,
        })
    }

    /// Est-ce à l'humain de jouer (partie en cours, aucune IA en calcul) ?
    pub fn tour_humain(&self) -> bool {
        self.fin_de_partie().is_none()
            && self.erreur_ia.is_none()
            && self.partie.index_joueur_courant == self.id_humain
    }

    /// Une IA est-elle en train de calculer son tour ?
    pub fn ia_en_calcul(&self) -> bool {
        self.calcul.is_some()
    }

    /// Nom du joueur courant (pour l'indicateur « X réfléchit… »)
    pub fn nom_joueur_courant(&self) -> &str {
        &self.partie.joueur_courant().nom
    }

    pub fn appliquer(&mut self, action: Action) {
        match action {
            Action::Quitter => self.quitter = true,
            Action::Piocher => self.piocher(),
            Action::NouvellePartie => self.nouvelle_partie(),
        }
    }

    /// À appeler régulièrement par la boucle principale : relève le tour
    /// d'une IA s'il est prêt, ou lance celui de l'IA dont c'est le tour.
    /// Ne bloque jamais.
    pub fn avancer(&mut self) {
        if let Some(calcul) = &self.calcul {
            match calcul.try_recv() {
                Ok(resultat) => self.recevoir_tour_ia(resultat),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    self.recevoir_tour_ia(Err("le calcul de l'IA s'est interrompu".to_string()))
                }
            }
            return;
        }
        self.lancer_tour_ia_si_besoin();
    }

    /// Comme `avancer`, mais attend la fin du calcul de l'IA en cours
    /// (tests, intégration).
    pub fn attendre_ia(&mut self) {
        self.lancer_tour_ia_si_besoin();
        if let Some(calcul) = self.calcul.as_ref() {
            let resultat = calcul
                .recv()
                .unwrap_or_else(|_| Err("le calcul de l'IA s'est interrompu".to_string()));
            self.recevoir_tour_ia(resultat);
        }
    }

    fn lancer_tour_ia_si_besoin(&mut self) {
        if self.calcul.is_some() || self.fin_de_partie().is_some() || self.erreur_ia.is_some() {
            return;
        }
        if let Siege::Ia(adversaire) = &self.sieges[self.partie.index_joueur_courant] {
            self.calcul = Some(adversaires::lancer_tour(
                adversaire.clone(),
                self.partie.clone(),
            ));
        }
    }

    fn recevoir_tour_ia(&mut self, resultat: Result<TourJoue, String>) {
        self.calcul = None;
        match resultat {
            Ok(tour) => {
                self.partie = tour.partie;
                self.journal.extend(tour.journal);
            }
            Err(erreur) => {
                let nom = self.nom_joueur_courant().to_string();
                self.erreur_ia = Some(format!("{nom} a échoué : {erreur}"));
            }
        }
    }

    /// L'humain pioche (ou passe si la pioche est vide) : son tour se termine
    fn piocher(&mut self) {
        if !self.tour_humain() {
            self.message = Some("Ce n'est pas votre tour.".to_string());
            return;
        }
        self.partie.ouvrir_tour();
        match self.partie.piocher() {
            Ok(tuile) => {
                self.message = None;
                self.journal.push(match tuile {
                    Some(tuile) => format!("Vous piochez {}", nom_tuile(&tuile)),
                    None => "Vous passez (pioche vide)".to_string(),
                });
            }
            Err(erreur) => {
                self.partie.annuler_tour();
                self.message = Some(erreur);
            }
        }
    }

    /// Nouvelle partie avec les mêmes noms et sièges, distribution aléatoire
    fn nouvelle_partie(&mut self) {
        if self.fin_de_partie().is_none() && self.erreur_ia.is_none() {
            return;
        }
        let noms = self.partie.joueurs.iter().map(|j| j.nom.clone()).collect();
        let partie = Partie::nouvelle(noms).expect("même configuration que la partie précédente");
        *self = Self::depuis_partie(partie, std::mem::take(&mut self.sieges));
    }
}

#[cfg(test)]
mod tests;
