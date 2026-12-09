use super::*;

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
