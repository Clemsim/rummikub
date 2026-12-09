//! État de l'application et transitions : aucune I/O, testable directement.
//! Seul le tour des IA passe par un thread (voir `adversaires::lancer_tour`),
//! relevé sans blocage par `avancer`. Le tour de l'humain s'édite dans un
//! brouillon (voir `brouillon`), soumis d'un coup à la validation.

use crate::adversaires::{self, Adversaire, TourJoue, nom_tuile};
use crate::brouillon::{Brouillon, Cible, Soumission};
use crate::config::Config;
use rummikub_core::combinaison::Combinaison;
use rummikub_core::coups::{Coup, coups_possibles};
use rummikub_core::partie::{Partie, VuePartie};
use rummikub_core::tuile::Tuile;
use std::sync::mpsc::{Receiver, TryRecvError};

/// Ce que l'utilisateur demande, indépendamment de la touche utilisée
/// (la correspondance touche -> action vit dans `entrees`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Quitter,
    Piocher,
    /// Relance une partie avec les mêmes joueurs (depuis l'écran de fin)
    NouvellePartie,
    /// Retourne à l'écran de configuration (depuis l'écran de fin)
    Menu,
    /// Déplace le curseur
    Deplacer(Direction),
    /// Passe du plateau à la main et inversement
    ChangerZone,
    /// Sélectionne ou désélectionne la tuile sous le curseur
    Selectionner,
    /// Dépose la sélection là où se trouve le curseur
    Deposer,
    /// Coupe la combinaison sous le curseur, avant la tuile pointée
    Couper,
    /// Valide le tour : soumet le brouillon au core
    Valider,
    /// Vide la sélection, ou à défaut remet le brouillon à zéro
    Annuler,
    /// Change l'ordre de tri de la main
    Trier,
    /// Ouvre ou ferme le panneau des suggestions
    Suggestions,
    /// Ouvre l'écran d'aide (n'importe quelle touche le ferme)
    Aide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Haut,
    Bas,
    Gauche,
    Droite,
}

/// Zone où se trouve le curseur
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Plateau,
    Main,
}

/// Le panneau des suggestions : les poses et manipulations énumérées par
/// le core, et celle qui est choisie
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestions {
    pub coups: Vec<Coup>,
    pub index: usize,
    /// Calculées depuis le brouillon (elles s'y ajoutent), ou depuis l'état
    /// du début de tour (elles le remplacent)
    pub depuis_brouillon: bool,
    /// Le plateau de référence : une manipulation est affichée par les
    /// combinaisons qu'elle change par rapport à lui
    pub plateau_base: Vec<Combinaison>,
}

/// Les suggestions pour le joueur courant (l'humain, tour non encore
/// ouvert côté partie), calculées par `coups_possibles` sur une copie :
/// - brouillon intact, ou invalide : depuis l'état du début de tour ;
/// - brouillon valide : depuis le brouillon déjà joué, pour enchaîner
///   plusieurs suggestions dans le même tour (comme les IA enchaînent
///   leurs coups). Avant la pose initiale, seules des poses complémentaires
///   sont proposées : le plateau reste intouchable pendant ce tour.
///
/// N'utilise que la main du joueur courant et le plateau : rien de caché.
/// Les doublons visuels (deux exemplaires d'une même tuile) sont fusionnés.
pub fn calculer_suggestions(partie: &Partie, brouillon: &Brouillon) -> Suggestions {
    let mut copie = partie.clone();
    let id = copie.index_joueur_courant;
    let brouillon_valide = brouillon.est_modifie()
        && brouillon
            .combinaisons
            .iter()
            .all(|combinaison| combinaison.est_valide());
    let mut depuis_brouillon = false;

    if brouillon_valide && !brouillon.a_fait_pose_initiale {
        // Simulation : la main restante peut poser librement, les poses
        // s'ajoutent à celles du brouillon pour atteindre les 30 points
        copie.plateau.combinaisons = brouillon.combinaisons.clone();
        copie.joueurs[id].main = brouillon.main.clone();
        copie.joueurs[id].a_fait_pose_initiale = true;
        copie.ouvrir_tour();
        depuis_brouillon = true;
    } else {
        copie.ouvrir_tour();
        if brouillon_valide {
            depuis_brouillon = copie
                .soumettre_plateau(brouillon.combinaisons.clone())
                .is_ok();
            if !depuis_brouillon {
                copie = partie.clone();
                copie.ouvrir_tour();
            }
        }
    }

    let poses_seulement = !brouillon.a_fait_pose_initiale;
    let mut vus = std::collections::HashSet::new();
    let coups = coups_possibles(&copie)
        .unwrap_or_default()
        .into_iter()
        .filter(|coup| match coup {
            Coup::Poser(_) => true,
            Coup::Manipuler(_) => !poses_seulement,
            Coup::Terminer | Coup::Piocher => false,
        })
        .filter(|coup| vus.insert(signature(coup)))
        .collect();
    Suggestions {
        coups,
        index: 0,
        depuis_brouillon,
        plateau_base: copie.plateau.combinaisons,
    }
}

/// Ce qui distingue visuellement un coup : les (couleur, valeur) de chaque
/// combinaison, sans les identifiants
fn signature(coup: &Coup) -> Vec<Vec<rummikub_core::tuile::TuileType>> {
    let combinaisons = match coup {
        Coup::Poser(c) | Coup::Manipuler(c) => c,
        Coup::Terminer | Coup::Piocher => return Vec::new(),
    };
    let mut signature: Vec<Vec<_>> = combinaisons
        .iter()
        .map(|combinaison| combinaison.Tuiles.iter().map(|t| t.Type).collect())
        .collect();
    signature
        .iter_mut()
        .for_each(|types| types.sort_by_key(|t| format!("{t:?}")));
    signature.sort_by_key(|types| format!("{types:?}"));
    signature
}

/// Position du curseur. Sur le plateau, `ligne` désigne une combinaison ;
/// la ligne qui suit la dernière est « nouvelle combinaison ». Dans la
/// main, seule `colonne` compte (index dans la main triée).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Curseur {
    pub zone: Zone,
    pub ligne: usize,
    pub colonne: usize,
}

impl Default for Curseur {
    fn default() -> Self {
        Self {
            zone: Zone::Main,
            ligne: 0,
            colonne: 0,
        }
    }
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
    /// Passe à vrai quand l'utilisateur demande l'écran de configuration
    pub retour_menu: bool,
    /// Historique des coups, du plus ancien au plus récent
    pub journal: Vec<String>,
    /// Message ponctuel pour l'humain (coup refusé, etc.)
    pub message: Option<String>,
    /// Une erreur d'IA arrête la partie : on l'affiche plutôt que de relancer
    pub erreur_ia: Option<String>,
    /// Le tour de l'humain en cours d'édition ; resynchronisé avec la
    /// partie après chaque tour
    pub brouillon: Brouillon,
    pub curseur: Curseur,
    /// Les suggestions sont-elles permises ? (option de la partie,
    /// désactivée par défaut : c'est une aide)
    pub suggestions_actives: bool,
    /// Panneau des suggestions, s'il est ouvert
    pub suggestions: Option<Suggestions>,
    /// L'écran d'aide est-il affiché ?
    pub aide_ouverte: bool,
    /// Les réglages qui ont lancé la partie, s'il y en a : « nouvelle
    /// partie » les reprend (place aléatoire retirée au sort)
    config: Option<Config>,
    /// Tour d'IA en cours de calcul dans un thread
    calcul: Option<CalculIa>,
}

impl App {
    /// Nouvelle partie selon les réglages de l'écran de configuration
    pub fn depuis_config(config: &Config) -> Result<Self, String> {
        let place = config.place_effective()?;
        let partie = match config.graine()? {
            Some(graine) => Partie::nouvelle_avec_graine(config.noms(place), graine)?,
            None => Partie::nouvelle(config.noms(place))?,
        };
        let mut app =
            Self::depuis_partie(partie, config.sieges(place)).avec_suggestions(config.suggestions);
        app.config = Some(config.clone());
        Ok(app)
    }

    /// Partie par défaut (l'humain contre un bot heuristique) à distribution
    /// déterministe : rejeu, tests
    pub fn nouvelle_avec_graine(graine: u64) -> Self {
        let config = Config {
            graine: graine.to_string(),
            ..Config::default()
        };
        Self::depuis_config(&config).expect("la configuration par défaut est valide")
    }

    /// Une partie déjà préparée, avec un siège par joueur. Exactement un
    /// siège doit être humain.
    pub fn depuis_partie(partie: Partie, sieges: Vec<Siege>) -> Self {
        assert_eq!(partie.joueurs.len(), sieges.len(), "un siège par joueur");
        let id_humain = sieges
            .iter()
            .position(|siege| *siege == Siege::Humain)
            .expect("un siège humain est requis");
        let brouillon = Brouillon::depuis_vue(
            &partie
                .vue_pour(id_humain)
                .expect("le siège humain est dans la partie"),
            Default::default(),
        );
        Self {
            partie,
            sieges,
            id_humain,
            quitter: false,
            retour_menu: false,
            journal: Vec::new(),
            message: None,
            erreur_ia: None,
            brouillon,
            curseur: Curseur::default(),
            suggestions_actives: false,
            suggestions: None,
            aide_ouverte: false,
            config: None,
            calcul: None,
        }
    }

    /// Active ou désactive l'option des suggestions
    pub fn avec_suggestions(mut self, actives: bool) -> Self {
        self.suggestions_actives = actives;
        self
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
        // Un message ne survit pas à l'action suivante
        self.message = None;
        // L'aide se ferme sur n'importe quelle touche (quitter reste possible)
        if self.aide_ouverte {
            self.aide_ouverte = false;
            self.quitter = action == Action::Quitter;
            return;
        }
        if action == Action::Aide {
            self.aide_ouverte = true;
            return;
        }
        if self.suggestions.is_some() {
            self.appliquer_dans_suggestions(action);
            return;
        }
        let resultat = match action {
            Action::Quitter => {
                self.quitter = true;
                Ok(())
            }
            Action::Piocher => self.piocher(),
            Action::NouvellePartie => {
                self.nouvelle_partie();
                Ok(())
            }
            Action::Menu => {
                // Seulement en fin de partie : une partie en cours ne se perd
                // pas sur une touche
                if self.fin_de_partie().is_some() || self.erreur_ia.is_some() {
                    self.retour_menu = true;
                }
                Ok(())
            }
            Action::Deplacer(direction) => {
                self.deplacer(direction);
                Ok(())
            }
            Action::ChangerZone => {
                self.curseur.zone = match self.curseur.zone {
                    Zone::Plateau => Zone::Main,
                    Zone::Main => Zone::Plateau,
                };
                self.borner_curseur();
                Ok(())
            }
            Action::Selectionner => self.selectionner(),
            Action::Deposer => self.deposer(),
            Action::Couper => self.couper(),
            Action::Valider => self.valider(),
            Action::Annuler => {
                if self.brouillon.selection_vide() {
                    self.synchroniser_brouillon();
                } else {
                    self.brouillon.vider_selection();
                }
                Ok(())
            }
            Action::Trier => {
                self.brouillon.trier(self.brouillon.tri.suivant());
                Ok(())
            }
            Action::Suggestions => self.ouvrir_suggestions(),
            // Traitée avant le match
            Action::Aide => Ok(()),
        };
        if let Err(message) = resultat {
            self.message = Some(message);
        }
    }

    fn ouvrir_suggestions(&mut self) -> Result<(), String> {
        if !self.suggestions_actives {
            return Err("Les suggestions sont désactivées pour cette partie.".to_string());
        }
        self.verifier_tour_humain()?;
        let suggestions = calculer_suggestions(&self.partie, &self.brouillon);
        if suggestions.coups.is_empty() {
            return Err(
                "Aucune suggestion : piochez (p), ou cherchez un remaniement vous-même."
                    .to_string(),
            );
        }
        self.suggestions = Some(suggestions);
        Ok(())
    }

    /// Panneau ouvert : ↑/↓ choisissent, Entrée applique, Échap ou ?
    /// ferment ; les autres actions sont ignorées (sauf quitter)
    fn appliquer_dans_suggestions(&mut self, action: Action) {
        let Some(suggestions) = self.suggestions.as_mut() else {
            return;
        };
        match action {
            Action::Deplacer(Direction::Haut) => {
                suggestions.index = suggestions.index.saturating_sub(1);
            }
            Action::Deplacer(Direction::Bas) => {
                suggestions.index = (suggestions.index + 1).min(suggestions.coups.len() - 1);
            }
            Action::Deposer => {
                let coup = suggestions.coups[suggestions.index].clone();
                let depuis_brouillon = suggestions.depuis_brouillon;
                self.suggestions = None;
                // Calculée depuis le début de tour, la suggestion remplace le
                // brouillon ; calculée depuis le brouillon, elle s'y ajoute
                if !depuis_brouillon {
                    self.synchroniser_brouillon();
                }
                match self.brouillon.appliquer_coup(&coup) {
                    Ok(()) => {
                        self.curseur = Curseur {
                            zone: Zone::Plateau,
                            ligne: self.brouillon.combinaisons.len().saturating_sub(1),
                            colonne: 0,
                        };
                        self.message = Some(
                            "Suggestion appliquée : ajustez-la, enchaînez (?) ou validez (v)."
                                .to_string(),
                        );
                    }
                    Err(erreur) => self.message = Some(erreur),
                }
            }
            Action::Annuler | Action::Suggestions => self.suggestions = None,
            Action::Quitter => self.quitter = true,
            _ => {}
        }
    }

    /// Nombre de lignes du plateau pour le curseur : les combinaisons plus
    /// la ligne « nouvelle combinaison »
    fn lignes_plateau(&self) -> usize {
        self.brouillon.combinaisons.len() + 1
    }

    /// Nombre de positions sur la ligne courante du curseur
    fn largeur_ligne(&self) -> usize {
        match self.curseur.zone {
            Zone::Main => self.brouillon.main.len(),
            Zone::Plateau => self
                .brouillon
                .combinaisons
                .get(self.curseur.ligne)
                .map_or(0, |combinaison| combinaison.Tuiles.len()),
        }
    }

    /// Ramène le curseur dans les bornes après un changement du brouillon
    fn borner_curseur(&mut self) {
        self.curseur.ligne = self.curseur.ligne.min(self.lignes_plateau() - 1);
        self.curseur.colonne = self
            .curseur
            .colonne
            .min(self.largeur_ligne().saturating_sub(1));
    }

    /// Flèches : gauche/droite le long d'une ligne, haut/bas entre les
    /// combinaisons ; descendre sous la dernière ligne du plateau mène à la
    /// main, monter depuis la main mène au plateau.
    fn deplacer(&mut self, direction: Direction) {
        let curseur = &mut self.curseur;
        match (direction, curseur.zone) {
            (Direction::Gauche, _) => curseur.colonne = curseur.colonne.saturating_sub(1),
            (Direction::Droite, _) => curseur.colonne += 1,
            (Direction::Haut, Zone::Plateau) => curseur.ligne = curseur.ligne.saturating_sub(1),
            (Direction::Haut, Zone::Main) => {
                curseur.zone = Zone::Plateau;
                curseur.ligne = usize::MAX;
            }
            (Direction::Bas, Zone::Plateau) => {
                if curseur.ligne >= self.brouillon.combinaisons.len() {
                    curseur.zone = Zone::Main;
                } else {
                    curseur.ligne += 1;
                }
            }
            (Direction::Bas, Zone::Main) => {}
        }
        self.borner_curseur();
    }

    /// La tuile sous le curseur, s'il y en a une
    pub fn tuile_sous_curseur(&self) -> Option<Tuile> {
        match self.curseur.zone {
            Zone::Main => self.brouillon.main.get(self.curseur.colonne).copied(),
            Zone::Plateau => self
                .brouillon
                .combinaisons
                .get(self.curseur.ligne)
                .and_then(|combinaison| combinaison.Tuiles.get(self.curseur.colonne))
                .copied(),
        }
    }

    fn verifier_tour_humain(&self) -> Result<(), String> {
        if self.tour_humain() {
            Ok(())
        } else {
            Err("Ce n'est pas votre tour.".to_string())
        }
    }

    fn selectionner(&mut self) -> Result<(), String> {
        self.verifier_tour_humain()?;
        let tuile = self
            .tuile_sous_curseur()
            .ok_or("Placez le curseur sur une tuile.")?;
        self.brouillon.basculer_selection(tuile.id)
    }

    /// Dépose la sélection : dans la combinaison sous le curseur, dans une
    /// nouvelle combinaison (ligne « nouvelle »), ou dans la main
    fn deposer(&mut self) -> Result<(), String> {
        self.verifier_tour_humain()?;
        let cible = match self.curseur.zone {
            Zone::Main => Cible::Main,
            Zone::Plateau if self.curseur.ligne >= self.brouillon.combinaisons.len() => {
                Cible::Nouvelle
            }
            Zone::Plateau => Cible::Combinaison(self.curseur.ligne),
        };
        if let Some(index) = self.brouillon.deposer(cible)? {
            // Le curseur suit les tuiles déposées
            self.curseur.ligne = index;
        }
        self.borner_curseur();
        Ok(())
    }

    fn couper(&mut self) -> Result<(), String> {
        self.verifier_tour_humain()?;
        if self.curseur.zone != Zone::Plateau {
            return Err("Placez le curseur sur une combinaison du plateau.".to_string());
        }
        self.brouillon
            .couper(self.curseur.ligne, self.curseur.colonne)?;
        self.curseur.ligne += 1;
        self.curseur.colonne = 0;
        Ok(())
    }

    /// Soumet le brouillon au core en un seul tour : pose (avant la pose
    /// initiale) ou nouvel état du plateau, puis fin de tour. Un refus du
    /// core laisse le brouillon intact pour corriger.
    fn valider(&mut self) -> Result<(), String> {
        self.verifier_tour_humain()?;
        let soumission = self.brouillon.soumission()?;
        let posees = self.brouillon.tuiles_posees();

        self.partie.ouvrir_tour();
        let resultat = match soumission {
            Soumission::Poser(combinaisons) => self.partie.poser_combinaisons(combinaisons),
            Soumission::Plateau(combinaisons) => {
                self.partie.soumettre_plateau(combinaisons).map(|()| 0)
            }
        }
        .and_then(|points| self.partie.terminer_tour().map(|()| points));

        match resultat {
            Ok(points) => {
                let liste: Vec<String> = posees.iter().map(nom_tuile).collect();
                self.journal.push(if points > 0 {
                    format!("Vous posez {} ({points} pts)", liste.join(", "))
                } else {
                    format!("Vous jouez {}", liste.join(", "))
                });
                self.synchroniser_brouillon();
                Ok(())
            }
            Err(erreur) => {
                self.partie.annuler_tour();
                Err(erreur)
            }
        }
    }

    /// Repart d'un brouillon identique à la partie (après un tour, ou pour
    /// annuler les modifications)
    fn synchroniser_brouillon(&mut self) {
        self.brouillon = Brouillon::depuis_vue(&self.vue(), self.brouillon.tri);
        self.suggestions = None;
        self.borner_curseur();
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
                self.synchroniser_brouillon();
            }
            Err(erreur) => {
                let nom = self.nom_joueur_courant().to_string();
                self.erreur_ia = Some(format!("{nom} a échoué : {erreur}"));
            }
        }
    }

    /// L'humain pioche (ou passe si la pioche est vide) : son tour se
    /// termine. Refusé si le brouillon contient des modifications, pour ne
    /// pas les perdre sans le vouloir.
    fn piocher(&mut self) -> Result<(), String> {
        self.verifier_tour_humain()?;
        if self.brouillon.est_modifie() {
            return Err(
                "Votre brouillon contient des modifications : validez (v) ou annulez (échap)."
                    .to_string(),
            );
        }
        self.partie.ouvrir_tour();
        match self.partie.piocher() {
            Ok(tuile) => {
                self.journal.push(match tuile {
                    Some(tuile) => format!("Vous piochez {}", nom_tuile(&tuile)),
                    None => "Vous passez (pioche vide)".to_string(),
                });
                self.synchroniser_brouillon();
                Ok(())
            }
            Err(erreur) => {
                self.partie.annuler_tour();
                Err(erreur)
            }
        }
    }

    /// Nouvelle partie avec les mêmes noms et sièges, distribution aléatoire
    fn nouvelle_partie(&mut self) {
        if self.fin_de_partie().is_none() && self.erreur_ia.is_none() {
            return;
        }
        // Mêmes réglages, mais distribution aléatoire : « nouvelle partie »
        // ne rejoue pas la même donne (pour cela : menu puis Entrée)
        if let Some(config) = &self.config {
            let config = Config {
                graine: String::new(),
                ..config.clone()
            };
            if let Ok(app) = Self::depuis_config(&config) {
                *self = app;
                return;
            }
        }
        let noms = self.partie.joueurs.iter().map(|j| j.nom.clone()).collect();
        let partie = Partie::nouvelle(noms).expect("même configuration que la partie précédente");
        let suggestions_actives = self.suggestions_actives;
        *self = Self::depuis_partie(partie, std::mem::take(&mut self.sieges))
            .avec_suggestions(suggestions_actives);
    }
}

#[cfg(test)]
mod tests;
