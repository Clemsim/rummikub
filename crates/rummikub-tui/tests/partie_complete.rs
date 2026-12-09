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
