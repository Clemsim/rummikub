//! Le bot heuristique : la baseline du projet. Sa stratégie tient en une
//! phrase — poser la combinaison qui rapporte le plus de points ce tour-ci,
//! sinon piocher. Les IA plus ambitieuses (MCTS, RL) devront battre CELA pour
//! justifier leur complexité.

use rummikub_core::coups::{Coup, coups_possibles, jouer_coup};
use rummikub_core::partie::Partie;

/// Choisit le coup du joueur courant : la pose la plus avantageuse s'il en
/// existe une (coups_possibles trie les poses par points décroissants),
/// sinon None — il faudra piocher.
pub fn choisir_coup(partie: &Partie) -> Result<Option<Coup>, String> {
    let coups = coups_possibles(partie)?;
    Ok(coups
        .into_iter()
        .find(|coup| matches!(coup, Coup::Poser(_))))
}

/// Joue le tour complet du joueur courant : la meilleure pose possible puis
/// fin de tour, ou pioche — ce qui termine le tour, même à pioche vide.
pub fn jouer_tour(partie: &mut Partie) -> Result<(), String> {
    jouer_tour_observe(partie, |_, _| {})
}

/// Comme jouer_tour, mais `observateur` reçoit chaque coup une fois joué,
/// avec les points qu'il a rapportés (une interface s'en sert pour
/// journaliser le tour sans dupliquer la stratégie).
pub fn jouer_tour_observe(
    partie: &mut Partie,
    mut observateur: impl FnMut(&Coup, u32),
) -> Result<(), String> {
    partie.ouvrir_tour();

    match choisir_coup(partie)? {
        Some(coup) => {
            let points = jouer_coup(partie, coup.clone())?;
            observateur(&coup, points);
            partie.terminer_tour()?;
            observateur(&Coup::Terminer, 0);
        }
        None => {
            partie.piocher()?;
            observateur(&Coup::Piocher, 0);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests;
