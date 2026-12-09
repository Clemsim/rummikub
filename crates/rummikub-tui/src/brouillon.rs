//! Le brouillon de tour : l'humain édite une copie locale du plateau et de
//! sa main, sans toucher à la partie. À la validation, le brouillon devient
//! une seule soumission au core (`poser_combinaisons` avant la pose
//! initiale, `soumettre_plateau` après). Voir l'ADR 0010.
//!
//! Le brouillon impose localement ce que le core vérifiera de toute façon,
//! pour guider l'humain avant même la validation :
//! - avant la pose initiale, les combinaisons déjà posées sont verrouillées ;
//! - une tuile venue du plateau ne peut pas rejoindre la main.
//!
//! Aucune I/O : tout se teste directement.

use rummikub_core::combinaison::Combinaison;
use rummikub_core::coups::Coup;
use rummikub_core::partie::VuePartie;
use rummikub_core::tuile::{Tuile, TuileType};
use std::collections::BTreeSet;

/// Points minimum de la pose initiale (règle officielle)
pub const POINTS_POSE_INITIALE: u32 = 30;

/// Ordre d'affichage de la main
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tri {
    /// Par couleur, puis par valeur : met les suites en évidence
    #[default]
    Couleur,
    /// Par valeur, puis par couleur : met les groupes en évidence
    Valeur,
}

impl Tri {
    pub fn suivant(self) -> Self {
        match self {
            Tri::Couleur => Tri::Valeur,
            Tri::Valeur => Tri::Couleur,
        }
    }
}

/// Où déposer les tuiles sélectionnées
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cible {
    /// Dans une combinaison existante du brouillon
    Combinaison(usize),
    /// Dans une nouvelle combinaison, ajoutée à la fin du plateau
    Nouvelle,
    /// De retour dans la main (seulement les tuiles qui en viennent)
    Main,
}

/// Ce que la validation du brouillon demande au core
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Soumission {
    /// Avant la pose initiale : les nouvelles combinaisons, toutes depuis la main
    Poser(Vec<Combinaison>),
    /// Après la pose initiale : le nouvel état complet du plateau
    Plateau(Vec<Combinaison>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brouillon {
    /// Le plateau en cours d'édition ; une combinaison peut être invalide
    /// ou incomplète tant que le tour n'est pas validé
    pub combinaisons: Vec<Combinaison>,
    /// La main restante, triée selon `tri`
    pub main: Vec<Tuile>,
    pub tri: Tri,
    /// Le joueur a-t-il déjà fait sa pose initiale ?
    pub a_fait_pose_initiale: bool,
    /// Identifiants des tuiles sélectionnées
    selection: BTreeSet<u8>,
    /// Avant la pose initiale, les `verrouillees` premières combinaisons
    /// (celles du plateau de départ) ne peuvent pas être touchées
    verrouillees: usize,
    /// Tuiles de la main au début du tour : seules elles peuvent y revenir
    ids_main_debut: BTreeSet<u8>,
    /// Le plateau de départ (rangé), pour savoir si quelque chose a changé
    plateau_debut: Vec<Combinaison>,
}

impl Brouillon {
    /// Brouillon de départ depuis la vue du joueur : aucune information
    /// cachée n'est nécessaire (plateau public + sa propre main).
    pub fn depuis_vue(vue: &VuePartie, tri: Tri) -> Self {
        let joueur = &vue.joueurs[vue.id_joueur];
        let main = joueur.main.clone().unwrap_or_default();
        let mut combinaisons = vue.plateau.combinaisons.clone();
        combinaisons.iter_mut().for_each(ranger);
        let verrouillees = if joueur.a_fait_pose_initiale {
            0
        } else {
            combinaisons.len()
        };
        let mut brouillon = Self {
            ids_main_debut: main.iter().map(|t| t.id).collect(),
            plateau_debut: combinaisons.clone(),
            combinaisons,
            main,
            tri,
            a_fait_pose_initiale: joueur.a_fait_pose_initiale,
            selection: BTreeSet::new(),
            verrouillees,
        };
        brouillon.trier(tri);
        brouillon
    }

    /// La combinaison `index` est-elle verrouillée (avant la pose initiale) ?
    pub fn est_verrouillee(&self, index: usize) -> bool {
        index < self.verrouillees
    }

    /// La tuile vient-elle de la main du joueur (posée pendant ce tour) ?
    pub fn vient_de_la_main(&self, id: u8) -> bool {
        self.ids_main_debut.contains(&id)
    }

    pub fn est_selectionnee(&self, id: u8) -> bool {
        self.selection.contains(&id)
    }

    pub fn selection_vide(&self) -> bool {
        self.selection.is_empty()
    }

    pub fn vider_selection(&mut self) {
        self.selection.clear();
    }

    /// La combinaison `index` a-t-elle changé pendant ce tour (nouvelle ou
    /// remaniée) ? Seules celles-là affichent leur validité.
    pub fn est_modifiee(&self, index: usize) -> bool {
        !self.plateau_debut.contains(&self.combinaisons[index])
    }

    /// Le brouillon diffère-t-il du plateau de départ ?
    pub fn est_modifie(&self) -> bool {
        self.combinaisons != self.plateau_debut
    }

    /// Change l'ordre d'affichage de la main
    pub fn trier(&mut self, tri: Tri) {
        self.tri = tri;
        trier_tuiles(&mut self.main, tri);
    }

    /// Sélectionne ou désélectionne une tuile de la main ou d'une
    /// combinaison non verrouillée
    pub fn basculer_selection(&mut self, id: u8) -> Result<(), String> {
        if !self.selection.remove(&id) {
            if let Some(index) = self.combinaison_de(id)
                && self.est_verrouillee(index)
            {
                return Err(
                    "Avant votre pose initiale, les combinaisons du plateau sont verrouillées."
                        .to_string(),
                );
            }
            self.selection.insert(id);
        }
        Ok(())
    }

    /// Déplace les tuiles sélectionnées vers la cible. Renvoie l'index de la
    /// combinaison qui les a reçues (None pour la main). Les combinaisons
    /// vidées disparaissent ; la sélection est vidée.
    pub fn deposer(&mut self, cible: Cible) -> Result<Option<usize>, String> {
        if self.selection.is_empty() {
            return Err("Sélectionnez d'abord des tuiles (espace).".to_string());
        }
        match cible {
            Cible::Combinaison(index) if index >= self.combinaisons.len() => {
                return Err("Cette combinaison n'existe pas.".to_string());
            }
            Cible::Combinaison(index) if self.est_verrouillee(index) => {
                return Err(
                    "Avant votre pose initiale, les combinaisons du plateau sont verrouillées."
                        .to_string(),
                );
            }
            Cible::Main if self.selection.iter().any(|id| !self.vient_de_la_main(*id)) => {
                return Err("Une tuile du plateau ne peut pas rejoindre votre main.".to_string());
            }
            _ => {}
        }

        // Extraction des tuiles sélectionnées, dans l'ordre d'affichage
        let mut deplacees = Vec::new();
        for combinaison in &mut self.combinaisons {
            combinaison.Tuiles.retain(|tuile| {
                let garder = !self.selection.contains(&tuile.id);
                if !garder {
                    deplacees.push(*tuile);
                }
                garder
            });
        }
        self.main.retain(|tuile| {
            let garder = !self.selection.contains(&tuile.id);
            if !garder {
                deplacees.push(*tuile);
            }
            garder
        });
        self.selection.clear();

        // Dépôt, avant de retirer les combinaisons vides pour que l'index
        // de la cible reste valable
        let mut recue = match cible {
            Cible::Combinaison(index) => {
                self.combinaisons[index].Tuiles.extend(deplacees);
                Some(index)
            }
            Cible::Nouvelle => {
                self.combinaisons.push(Combinaison::nouvelle(deplacees));
                Some(self.combinaisons.len() - 1)
            }
            Cible::Main => {
                self.main.extend(deplacees);
                trier_tuiles(&mut self.main, self.tri);
                None
            }
        };

        // Retrait des combinaisons vides (jamais les verrouillées, intactes)
        // en recalculant l'index de la cible
        let mut index = 0;
        let mut decalage = 0;
        self.combinaisons.retain(|combinaison| {
            let garder = !combinaison.Tuiles.is_empty();
            if !garder && recue.is_some_and(|cible| index < cible) {
                decalage += 1;
            }
            index += 1;
            garder
        });
        recue = recue.map(|cible| cible - decalage);
        self.combinaisons.iter_mut().for_each(ranger);
        Ok(recue)
    }

    /// Coupe la combinaison `index` avant la tuile `position` : les tuiles
    /// suivantes forment une nouvelle combinaison placée juste après.
    pub fn couper(&mut self, index: usize, position: usize) -> Result<(), String> {
        if index >= self.combinaisons.len() {
            return Err("Placez le curseur sur une combinaison.".to_string());
        }
        if self.est_verrouillee(index) {
            return Err(
                "Avant votre pose initiale, les combinaisons du plateau sont verrouillées."
                    .to_string(),
            );
        }
        let tuiles = &mut self.combinaisons[index].Tuiles;
        if position == 0 || position >= tuiles.len() {
            return Err(
                "Placez le curseur à l'intérieur de la combinaison pour la couper.".to_string(),
            );
        }
        let fin = tuiles.split_off(position);
        self.combinaisons
            .insert(index + 1, Combinaison::nouvelle(fin));
        Ok(())
    }

    /// Points des nouvelles combinaisons valides : le compteur de la pose
    /// initiale (les combinaisons verrouillées ne comptent pas)
    pub fn points_nouvelles(&self) -> u32 {
        self.combinaisons[self.verrouillees..]
            .iter()
            .filter(|combinaison| combinaison.est_valide())
            .map(Combinaison::points)
            .sum()
    }

    /// Les tuiles de la main posées sur le plateau du brouillon
    pub fn tuiles_posees(&self) -> Vec<Tuile> {
        self.combinaisons
            .iter()
            .flat_map(|combinaison| &combinaison.Tuiles)
            .filter(|tuile| self.vient_de_la_main(tuile.id))
            .copied()
            .collect()
    }

    /// Ce que la validation enverrait au core, ou pourquoi elle est refusée.
    /// Les vérifications locales donnent un message clair ; le core reste
    /// l'arbitre final.
    pub fn soumission(&self) -> Result<Soumission, String> {
        if self.tuiles_posees().is_empty() {
            return Err("Posez au moins une tuile de votre main, ou piochez (p).".to_string());
        }
        for (i, combinaison) in self.combinaisons.iter().enumerate() {
            if !combinaison.est_valide() {
                return Err(format!("La combinaison n°{} est invalide.", i + 1));
            }
        }
        if self.a_fait_pose_initiale {
            return Ok(Soumission::Plateau(self.combinaisons.clone()));
        }
        let points = self.points_nouvelles();
        if points < POINTS_POSE_INITIALE {
            return Err(format!(
                "Pose initiale : {points} points, il en faut au moins {POINTS_POSE_INITIALE}."
            ));
        }
        Ok(Soumission::Poser(
            self.combinaisons[self.verrouillees..].to_vec(),
        ))
    }

    /// Applique une suggestion (`coups_possibles`) au brouillon : une pose
    /// ajoute ses combinaisons à la fin du plateau, une manipulation remplace
    /// le plateau. Chaque tuile ajoutée doit être dans la main du brouillon.
    /// À appeler sur un brouillon de départ : les suggestions sont calculées
    /// depuis l'état du début de tour.
    pub fn appliquer_coup(&mut self, coup: &Coup) -> Result<(), String> {
        let (nouvelles, plateau) = match coup {
            Coup::Poser(combinaisons) => (combinaisons.clone(), None),
            Coup::Manipuler(plateau) => (Vec::new(), Some(plateau.clone())),
            Coup::Terminer | Coup::Piocher => {
                return Err("Ce coup ne s'applique pas au brouillon.".to_string());
            }
        };
        let ids_plateau: BTreeSet<u8> = self
            .combinaisons
            .iter()
            .flat_map(|combinaison| &combinaison.Tuiles)
            .map(|tuile| tuile.id)
            .collect();
        let ids_main: BTreeSet<u8> = self.main.iter().map(|tuile| tuile.id).collect();
        let ajoutees: BTreeSet<u8> = nouvelles
            .iter()
            .chain(plateau.iter().flatten())
            .flat_map(|combinaison| &combinaison.Tuiles)
            .map(|tuile| tuile.id)
            .filter(|id| !ids_plateau.contains(id))
            .collect();
        if !ajoutees.is_subset(&ids_main) {
            return Err("Cette suggestion ne correspond plus à votre main.".to_string());
        }

        self.selection.clear();
        if let Some(plateau) = plateau {
            self.combinaisons = plateau;
        }
        self.combinaisons.extend(nouvelles);
        self.combinaisons.iter_mut().for_each(ranger);
        self.main.retain(|tuile| !ajoutees.contains(&tuile.id));
        Ok(())
    }

    /// Index de la combinaison qui contient la tuile, s'il y en a une
    fn combinaison_de(&self, id: u8) -> Option<usize> {
        self.combinaisons
            .iter()
            .position(|combinaison| combinaison.Tuiles.iter().any(|t| t.id == id))
    }
}

/// Trie des tuiles selon l'ordre choisi, jokers à la fin
pub fn trier_tuiles(tuiles: &mut [Tuile], tri: Tri) {
    tuiles.sort_by_key(|tuile| match (tuile.Type, tri) {
        (TuileType::Standard { couleur, valeur }, Tri::Couleur) => (0, couleur as u8, valeur),
        (TuileType::Standard { couleur, valeur }, Tri::Valeur) => (0, valeur, couleur as u8),
        (TuileType::Joker, _) => (1, 0, 0),
    });
}

/// Range une combinaison pour l'affichage (la validité ne dépend pas de
/// l'ordre) : un groupe par couleur, une suite par valeur avec les jokers
/// dans les trous, sinon par couleur puis valeur. Jokers en fin par défaut.
pub fn ranger(combinaison: &mut Combinaison) {
    let (jokers, mut standard): (Vec<Tuile>, Vec<Tuile>) = combinaison
        .Tuiles
        .iter()
        .partition(|tuile| tuile.est_joker());
    let valeurs: BTreeSet<u8> = standard.iter().map(valeur).collect();
    let couleurs: BTreeSet<u8> = standard.iter().map(couleur).collect();

    if valeurs.len() <= 1 {
        // Groupe (ou combinaison réduite à des jokers)
        trier_tuiles(&mut standard, Tri::Couleur);
        standard.extend(jokers);
        combinaison.Tuiles = standard;
        return;
    }
    if couleurs.len() > 1 {
        trier_tuiles(&mut standard, Tri::Couleur);
        standard.extend(jokers);
        combinaison.Tuiles = standard;
        return;
    }

    // Suite : jokers dans les trous, le reste après (ou avant si la suite
    // touche déjà le 13)
    standard.sort_by_key(valeur);
    let mut jokers = jokers.into_iter();
    let mut rangees: Vec<Tuile> = Vec::with_capacity(combinaison.Tuiles.len());
    let mut fin = 0u8;
    for tuile in standard {
        if let Some(precedente) = rangees.iter().rev().find(|t| !t.est_joker()) {
            let trou = valeur(&tuile).saturating_sub(valeur(precedente) + 1);
            for _ in 0..trou {
                match jokers.next() {
                    Some(joker) => rangees.push(joker),
                    None => break,
                }
            }
        }
        fin = valeur(&tuile);
        rangees.push(tuile);
    }
    for joker in jokers {
        if fin < 13 {
            fin += 1;
            rangees.push(joker);
        } else {
            rangees.insert(0, joker);
        }
    }
    combinaison.Tuiles = rangees;
}

fn valeur(tuile: &Tuile) -> u8 {
    match tuile.Type {
        TuileType::Standard { valeur, .. } => valeur,
        TuileType::Joker => 0,
    }
}

fn couleur(tuile: &Tuile) -> u8 {
    match tuile.Type {
        TuileType::Standard { couleur, .. } => couleur as u8,
        TuileType::Joker => u8::MAX,
    }
}

#[cfg(test)]
mod tests;
