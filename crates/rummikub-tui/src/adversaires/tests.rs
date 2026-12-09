use super::*;
use rummikub_core::combinaison::Combinaison;

fn partie_a_deux(graine: u64) -> Partie {
    Partie::nouvelle_avec_graine(vec!["Alice".to_string(), "Bob".to_string()], graine).unwrap()
}

#[test]
fn tile_names_are_readable() {
    assert_eq!(
        nom_tuile(&Tuile::nouvelle_standard(0, Couleur::Rouge, 7)),
        "7 rouge"
    );
    assert_eq!(nom_tuile(&Tuile::nouveau_joker(1)), "joker");
}

#[test]
fn meld_description_lists_tiles_and_points() {
    let coup = Coup::Poser(vec![Combinaison::nouvelle(vec![
        Tuile::nouvelle_standard(0, Couleur::Bleu, 10),
        Tuile::nouvelle_standard(1, Couleur::Bleu, 11),
        Tuile::nouvelle_standard(2, Couleur::Bleu, 12),
    ])]);
    assert_eq!(
        decrire_coup("Bot", &coup, 33, false).as_deref(),
        Some("Bot pose 10 bleu, 11 bleu, 12 bleu (33 pts)")
    );
    assert_eq!(decrire_coup("Bot", &Coup::Terminer, 0, false), None);
    assert_eq!(
        decrire_coup("Bot", &Coup::Piocher, 0, true).as_deref(),
        Some("Bot passe (pioche vide)")
    );
}

#[test]
fn heuristic_draws_without_a_meld() {
    let mut partie = partie_a_deux(3);
    // Main sans aucune combinaison possible : le bot doit piocher
    partie.joueurs[0].main = vec![
        Tuile::nouvelle_standard(0, Couleur::Rouge, 1),
        Tuile::nouvelle_standard(1, Couleur::Bleu, 5),
    ];
    let journal = Adversaire::Heuristique.jouer_tour(&mut partie).unwrap();
    assert_eq!(journal, vec!["Alice pioche".to_string()]);
    assert_eq!(partie.joueurs[0].main.len(), 3);
    assert_eq!(partie.index_joueur_courant, 1);
}

#[test]
fn heuristic_plays_initial_meld_and_ends_turn() {
    let mut partie = partie_a_deux(3);
    partie.joueurs[0].main = vec![
        Tuile::nouvelle_standard(0, Couleur::Rouge, 10),
        Tuile::nouvelle_standard(1, Couleur::Bleu, 10),
        Tuile::nouvelle_standard(2, Couleur::Jaune, 10),
        Tuile::nouvelle_standard(3, Couleur::Noir, 2),
    ];
    let journal = Adversaire::Heuristique.jouer_tour(&mut partie).unwrap();
    assert_eq!(journal.len(), 1);
    assert!(journal[0].starts_with("Alice pose"), "{journal:?}");
    assert!(journal[0].ends_with("(30 pts)"), "{journal:?}");
    assert_eq!(partie.plateau.combinaisons.len(), 1);
    assert_eq!(partie.index_joueur_courant, 1);
}

#[test]
fn threaded_turn_returns_updated_game() {
    let partie = partie_a_deux(5);
    let tour = lancer_tour(Adversaire::Heuristique, partie.clone())
        .recv()
        .unwrap()
        .unwrap();
    assert_eq!(tour.partie.index_joueur_courant, 1);
    assert!(!tour.journal.is_empty());
}

#[test]
fn ismcts_plays_a_full_turn_and_logs_it() {
    let mut partie = partie_a_deux(5);
    let journal = Adversaire::Ismcts { simulations: 20 }
        .jouer_tour(&mut partie)
        .unwrap();
    assert!(!journal.is_empty());
    assert!(
        journal.iter().all(|ligne| ligne.starts_with("Alice ")),
        "{journal:?}"
    );
    assert_eq!(partie.index_joueur_courant, 1);
}
