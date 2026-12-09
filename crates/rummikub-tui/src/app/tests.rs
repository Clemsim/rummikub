use super::*;
use rummikub_core::tuile::{Couleur, Tuile};

#[test]
fn quit_action_sets_flag() {
    let mut app = App::nouvelle_avec_graine(42);
    assert!(!app.quitter);
    app.appliquer(Action::Quitter);
    assert!(app.quitter);
}

#[test]
fn view_hides_opponent_hand() {
    let app = App::nouvelle_avec_graine(42);
    let vue = app.vue();
    assert_eq!(vue.id_joueur, 0);
    assert_eq!(vue.joueurs[0].main.as_ref().map(Vec::len), Some(14));
    assert!(vue.joueurs[1].main.is_none());
    assert_eq!(vue.joueurs[1].taille_main, 14);
}

#[test]
fn same_seed_gives_same_game() {
    let a = App::nouvelle_avec_graine(7);
    let b = App::nouvelle_avec_graine(7);
    assert_eq!(a.partie.joueurs[0].main, b.partie.joueurs[0].main);
}

#[test]
fn human_draw_ends_turn_and_logs_tile() {
    let mut app = App::nouvelle_avec_graine(42);
    assert!(app.tour_humain());
    app.appliquer(Action::Piocher);
    assert_eq!(app.partie.joueurs[0].main.len(), 15);
    assert_eq!(app.partie.index_joueur_courant, 1);
    assert!(
        app.journal[0].starts_with("Vous piochez "),
        "{:?}",
        app.journal
    );
    assert!(!app.tour_humain());
}

#[test]
fn drawing_out_of_turn_is_refused() {
    let mut app = App::nouvelle_avec_graine(42);
    app.appliquer(Action::Piocher);
    app.appliquer(Action::Piocher);
    assert_eq!(app.partie.joueurs[0].main.len(), 15);
    assert_eq!(app.message.as_deref(), Some("Ce n'est pas votre tour."));
}

#[test]
fn ai_turn_runs_and_gives_hand_back() {
    let mut app = App::nouvelle_avec_graine(42);
    app.appliquer(Action::Piocher);
    app.attendre_ia();
    assert!(!app.ia_en_calcul());
    assert!(app.tour_humain());
    assert_eq!(app.journal.len(), 2, "{:?}", app.journal);
    assert!(app.journal[1].starts_with("Bot "), "{:?}", app.journal);
}

#[test]
fn game_over_on_empty_hand_and_restart() {
    let mut partie =
        Partie::nouvelle_avec_graine(vec!["Vous".to_string(), "Bot".to_string()], 1).unwrap();
    partie.joueurs[1].main.clear();
    partie.joueurs[0].main = vec![
        Tuile::nouvelle_standard(0, Couleur::Rouge, 9),
        Tuile::nouveau_joker(1),
    ];
    let mut app = App::depuis_partie(
        partie,
        vec![Siege::Humain, Siege::Ia(Adversaire::Heuristique)],
    );

    let fin = app
        .fin_de_partie()
        .expect("la main vide du bot termine la partie");
    assert_eq!(fin.issue, Issue::Victoire(1));
    assert_eq!(fin.valeurs_mains[0], ("Vous".to_string(), 39));
    assert!(!app.tour_humain());

    app.appliquer(Action::NouvellePartie);
    assert!(app.fin_de_partie().is_none());
    assert!(app.journal.is_empty());
    assert_eq!(app.partie.joueurs[0].main.len(), 14);
}

#[test]
fn new_game_is_ignored_while_playing() {
    let mut app = App::nouvelle_avec_graine(42);
    let main_avant = app.partie.joueurs[0].main.clone();
    app.appliquer(Action::NouvellePartie);
    assert_eq!(app.partie.joueurs[0].main, main_avant);
}
