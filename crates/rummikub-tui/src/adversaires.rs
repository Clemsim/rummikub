//! Les adversaires artificiels vus depuis le TUI : chacun joue un tour
//! complet, coup par coup, pour que chaque coup apparaisse dans le journal.
//! Le tour se calcule dans un thread (`lancer_tour`) : une recherche longue
//! (ISMCTS) ne doit pas figer l'interface.

use rummikub_core::coups::{Coup, jouer_coup};
use rummikub_core::partie::Partie;
use rummikub_core::tuile::{Couleur, Tuile, TuileType};
use rummikub_ia::bot_heuristique;
use std::sync::mpsc::{self, Receiver};
use std::thread;

/// Un joueur artificiel disponible dans le TUI
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Adversaire {
    /// Pose la combinaison qui rapporte le plus, sinon pioche
    Heuristique,
}

/// Ce que renvoie le thread de calcul : la partie après le tour de l'IA et
/// la description de chaque coup joué
#[derive(Debug, Clone)]
pub struct TourJoue {
    pub partie: Partie,
    pub journal: Vec<String>,
}

impl Adversaire {
    /// Joue le tour complet du joueur courant et décrit chaque coup.
    /// Même logique que `bot_heuristique::jouer_tour`, mais coup par coup
    /// pour pouvoir journaliser.
    pub fn jouer_tour(&self, partie: &mut Partie) -> Result<Vec<String>, String> {
        let nom = partie.joueur_courant().nom.clone();
        let mut journal = Vec::new();
        partie.ouvrir_tour();
        match self {
            Adversaire::Heuristique => match bot_heuristique::choisir_coup(partie)? {
                Some(coup) => {
                    let points = jouer_coup(partie, coup.clone())?;
                    journal.push(decrire_coup(&nom, &coup, points));
                    partie.terminer_tour()?;
                }
                None => {
                    let pioche_vide = partie.pioche.is_empty();
                    partie.piocher()?;
                    journal.push(decrire_pioche(&nom, pioche_vide));
                }
            },
        }
        Ok(journal)
    }
}

/// Lance le tour de l'IA dans un thread, sur une copie de la partie. Le
/// résultat arrive sur le canal renvoyé.
pub fn lancer_tour(
    adversaire: Adversaire,
    mut partie: Partie,
) -> Receiver<Result<TourJoue, String>> {
    let (emetteur, recepteur) = mpsc::channel();
    thread::spawn(move || {
        let resultat = adversaire
            .jouer_tour(&mut partie)
            .map(|journal| TourJoue { partie, journal });
        // L'appli a pu être fermée entre-temps : l'envoi peut échouer sans gravité
        let _ = emetteur.send(resultat);
    });
    recepteur
}

/// Nom lisible d'une tuile pour le journal : « 7 rouge », « joker »
pub fn nom_tuile(tuile: &Tuile) -> String {
    match tuile.Type {
        TuileType::Standard { couleur, valeur } => {
            let couleur = match couleur {
                Couleur::Rouge => "rouge",
                Couleur::Bleu => "bleu",
                Couleur::Jaune => "jaune",
                Couleur::Noir => "noir",
            };
            format!("{valeur} {couleur}")
        }
        TuileType::Joker => "joker".to_string(),
    }
}

/// Description d'une pioche (le contenu de la tuile piochée reste secret)
pub fn decrire_pioche(nom: &str, pioche_vide: bool) -> String {
    if pioche_vide {
        format!("{nom} passe (pioche vide)")
    } else {
        format!("{nom} pioche")
    }
}

/// Description d'un coup pour le journal
pub fn decrire_coup(nom: &str, coup: &Coup, points: u32) -> String {
    match coup {
        Coup::Poser(combinaisons) => {
            let combinaisons: Vec<String> = combinaisons
                .iter()
                .map(|combinaison| {
                    combinaison
                        .Tuiles
                        .iter()
                        .map(nom_tuile)
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .collect();
            format!("{nom} pose {} ({points} pts)", combinaisons.join(" | "))
        }
        Coup::Manipuler(_) => format!("{nom} remanie le plateau"),
        Coup::Terminer => format!("{nom} termine son tour"),
        Coup::Piocher => decrire_pioche(nom, false),
    }
}

#[cfg(test)]
mod tests;
