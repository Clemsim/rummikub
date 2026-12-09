//! Partie complète pilotée uniquement par des actions : l'humain pioche à
//! chaque tour, le bot joue. La partie doit se terminer (victoire du bot ou
//! blocage une fois la pioche vide) sans erreur.

use rummikub_tui::app::{Action, App};

#[test]
fn test_full_game_driven_by_actions_ends() {
    let mut app = App::nouvelle_avec_graine(11);
    let mut tours = 0;
    while app.fin_de_partie().is_none() {
        assert!(app.erreur_ia.is_none(), "{:?}", app.erreur_ia);
        assert!(tours < 500, "la partie devrait finir");
        if app.tour_humain() {
            app.appliquer(Action::Piocher);
            assert!(app.message.is_none(), "{:?}", app.message);
        } else {
            app.attendre_ia();
        }
        tours += 1;
    }
    // Chaque tour a laissé une trace dans le journal
    assert_eq!(app.journal.len(), tours);
}

/// L'humain joue, via le brouillon, les poses que choisirait le bot
/// heuristique : chaque soumission du brouillon doit être acceptée par le
/// core, avant comme après la pose initiale, sur plusieurs parties.
#[test]
fn test_draft_submissions_are_accepted_by_core() {
    use rummikub_core::coups::Coup;
    use rummikub_ia::bot_heuristique;
    use rummikub_tui::brouillon::Cible;

    let mut poses = 0;
    for graine in 0..10 {
        let mut app = App::nouvelle_avec_graine(graine);
        let mut tours = 0;
        while app.fin_de_partie().is_none() && tours < 400 {
            assert!(app.erreur_ia.is_none(), "{:?}", app.erreur_ia);
            if !app.tour_humain() {
                app.attendre_ia();
                tours += 1;
                continue;
            }
            // Le choix du bot, calculé sur une copie avec le tour ouvert
            let mut copie = app.partie.clone();
            copie.ouvrir_tour();
            match bot_heuristique::choisir_coup(&copie).unwrap() {
                Some(Coup::Poser(combinaisons)) => {
                    for combinaison in combinaisons {
                        for tuile in &combinaison.Tuiles {
                            app.brouillon.basculer_selection(tuile.id).unwrap();
                        }
                        app.brouillon.deposer(Cible::Nouvelle).unwrap();
                    }
                    app.appliquer(Action::Valider);
                    assert!(app.message.is_none(), "graine {graine} : {:?}", app.message);
                    poses += 1;
                }
                _ => {
                    app.appliquer(Action::Piocher);
                    assert!(app.message.is_none(), "graine {graine} : {:?}", app.message);
                }
            }
            tours += 1;
        }
    }
    assert!(
        poses > 10,
        "le test doit réellement exercer des poses ({poses})"
    );
}

/// L'humain applique à chaque tour la première suggestion puis valide :
/// poses comme remaniements, chaque suggestion appliquée au brouillon doit
/// être acceptée par le core.
#[test]
fn test_applied_suggestions_are_accepted_by_core() {
    use rummikub_core::coups::Coup;
    use rummikub_tui::app::suggestions_pour;

    let mut remaniements = 0;
    for graine in 0..10 {
        let mut app = App::nouvelle_avec_graine(graine);
        let mut tours = 0;
        while app.fin_de_partie().is_none() && tours < 400 {
            assert!(app.erreur_ia.is_none(), "{:?}", app.erreur_ia);
            if !app.tour_humain() {
                app.attendre_ia();
            } else {
                let suggestions = suggestions_pour(&app.partie);
                if suggestions.is_empty() {
                    app.appliquer(Action::Piocher);
                } else {
                    if matches!(suggestions[0], Coup::Manipuler(_)) {
                        remaniements += 1;
                    }
                    app.appliquer(Action::Suggestions);
                    app.appliquer(Action::Deposer);
                    app.appliquer(Action::Valider);
                }
                assert!(app.message.is_none(), "graine {graine} : {:?}", app.message);
            }
            tours += 1;
        }
    }
    assert!(
        remaniements > 0,
        "le test doit aussi exercer des remaniements"
    );
}
