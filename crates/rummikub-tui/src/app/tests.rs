use super::*;
use crate::brouillon::Cible;
use rummikub_core::tuile::{Couleur, Tuile};

fn std(id: u8, couleur: Couleur, valeur: u8) -> Tuile {
    Tuile::nouvelle_standard(id, couleur, valeur)
}

/// App sur une partie à deux où la main de l'humain est imposée
fn app_avec_main(main: Vec<Tuile>) -> App {
    let mut partie =
        Partie::nouvelle_avec_graine(vec!["Vous".to_string(), "Bot".to_string()], 1).unwrap();
    partie.joueurs[0].main = main;
    App::depuis_partie(
        partie,
        vec![Siege::Humain, Siege::Ia(Adversaire::Heuristique)],
    )
    .avec_suggestions(true)
}

fn actions(app: &mut App, liste: &[Action]) {
    for action in liste {
        app.appliquer(*action);
    }
}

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

#[test]
fn initial_meld_with_keyboard_actions() {
    use Action::*;
    let mut app = app_avec_main(vec![
        std(1, Couleur::Rouge, 10),
        std(2, Couleur::Bleu, 10),
        std(3, Couleur::Jaune, 10),
        std(4, Couleur::Noir, 2),
    ]);
    // Main triée par couleur : 10R 10B 10J 2N ; on choisit les trois 10
    actions(
        &mut app,
        &[
            Selectionner,
            Deplacer(Direction::Droite),
            Selectionner,
            Deplacer(Direction::Droite),
            Selectionner,
        ],
    );
    // Monter depuis la main mène à la ligne « nouvelle combinaison »
    actions(&mut app, &[Deplacer(Direction::Haut), Deposer]);
    assert_eq!(app.message, None);
    assert_eq!(app.brouillon.combinaisons.len(), 1);
    assert_eq!(app.curseur.zone, Zone::Plateau);

    app.appliquer(Valider);
    assert_eq!(app.message, None);
    assert_eq!(app.partie.plateau.combinaisons.len(), 1);
    assert!(app.partie.joueurs[0].a_fait_pose_initiale);
    assert_eq!(app.partie.index_joueur_courant, 1);
    assert_eq!(
        app.journal.last().map(String::as_str),
        Some("Vous posez 10 rouge, 10 bleu, 10 jaune (30 pts)")
    );
    // Le brouillon repart de la partie : plus rien de modifié
    assert!(!app.brouillon.est_modifie());
}

#[test]
fn refused_validation_keeps_draft_and_shows_reason() {
    use Action::*;
    let mut app = app_avec_main(vec![
        std(1, Couleur::Rouge, 3),
        std(2, Couleur::Bleu, 3),
        std(3, Couleur::Jaune, 3),
    ]);
    actions(
        &mut app,
        &[
            Selectionner,
            Deplacer(Direction::Droite),
            Selectionner,
            Deplacer(Direction::Droite),
            Selectionner,
            Deplacer(Direction::Haut),
            Deposer,
            Valider,
        ],
    );
    assert_eq!(
        app.message.as_deref(),
        Some("Pose initiale : 9 points, il en faut au moins 30.")
    );
    assert!(app.brouillon.est_modifie());
    assert_eq!(app.partie.index_joueur_courant, 0);
    assert!(app.partie.plateau.combinaisons.is_empty());

    // Piocher est refusé tant que le brouillon est modifié…
    app.appliquer(Piocher);
    assert!(app.message.as_deref().unwrap().contains("brouillon"));
    // … et Échap remet tout à zéro
    app.appliquer(Annuler);
    assert!(!app.brouillon.est_modifie());
    assert_eq!(app.brouillon.main.len(), 3);
    app.appliquer(Piocher);
    assert_eq!(app.message, None);
    assert_eq!(app.partie.index_joueur_courant, 1);
}

#[test]
fn escape_clears_selection_before_resetting_draft() {
    let mut app = app_avec_main(vec![std(1, Couleur::Rouge, 3), std(2, Couleur::Bleu, 3)]);
    app.appliquer(Action::Selectionner);
    assert!(!app.brouillon.selection_vide());
    app.appliquer(Action::Annuler);
    assert!(app.brouillon.selection_vide());
}

#[test]
fn cursor_stays_in_bounds() {
    use Action::*;
    let mut app = app_avec_main(vec![std(1, Couleur::Rouge, 3), std(2, Couleur::Bleu, 3)]);
    actions(&mut app, &[Deplacer(Direction::Droite); 5]);
    assert_eq!(app.curseur.colonne, 1);
    actions(&mut app, &[Deplacer(Direction::Bas)]);
    assert_eq!(app.curseur.zone, Zone::Main);
    // Plateau vide : seule la ligne « nouvelle combinaison » existe
    actions(&mut app, &[ChangerZone]);
    assert_eq!(
        app.curseur,
        Curseur {
            zone: Zone::Plateau,
            ligne: 0,
            colonne: 0
        }
    );
    actions(
        &mut app,
        &[Deplacer(Direction::Haut), Deplacer(Direction::Bas)],
    );
    assert_eq!(app.curseur.zone, Zone::Main);
}

#[test]
fn editing_is_refused_outside_human_turn() {
    let mut app = App::nouvelle_avec_graine(42);
    app.appliquer(Action::Piocher);
    app.appliquer(Action::Selectionner);
    assert_eq!(app.message.as_deref(), Some("Ce n'est pas votre tour."));
}

#[test]
fn suggestions_open_apply_and_validate() {
    use Action::*;
    let mut app = app_avec_main(vec![
        std(1, Couleur::Rouge, 10),
        std(2, Couleur::Bleu, 10),
        std(3, Couleur::Jaune, 10),
        std(4, Couleur::Noir, 2),
    ]);
    app.appliquer(Suggestions);
    let panneau = app.suggestions.as_ref().expect("une pose de 30 existe");
    assert_eq!(panneau.coups.len(), 1);

    // Les flèches restent dans le panneau, le curseur ne bouge pas
    let curseur = app.curseur;
    actions(
        &mut app,
        &[Deplacer(Direction::Bas), Deplacer(Direction::Haut)],
    );
    assert_eq!(app.curseur, curseur);
    assert_eq!(app.suggestions.as_ref().unwrap().index, 0);

    app.appliquer(Deposer);
    assert!(app.suggestions.is_none());
    assert_eq!(app.brouillon.combinaisons.len(), 1);
    assert_eq!(app.curseur.zone, Zone::Plateau);
    app.appliquer(Valider);
    assert_eq!(app.message, None);
    assert!(app.partie.joueurs[0].a_fait_pose_initiale);
}

#[test]
fn suggestions_replace_a_modified_draft_and_escape_closes() {
    use Action::*;
    let mut app = app_avec_main(vec![
        std(1, Couleur::Rouge, 10),
        std(2, Couleur::Bleu, 10),
        std(3, Couleur::Jaune, 10),
        std(4, Couleur::Noir, 2),
    ]);
    // Brouillon modifié : le 2 noir seul dans une combinaison
    actions(&mut app, &[Deplacer(Direction::Droite); 3]);
    actions(
        &mut app,
        &[Selectionner, Deplacer(Direction::Haut), Deposer],
    );
    assert!(app.brouillon.est_modifie());

    actions(&mut app, &[Suggestions, Annuler]);
    assert!(app.suggestions.is_none());
    assert!(
        app.brouillon.est_modifie(),
        "fermer ne touche pas au brouillon"
    );

    actions(&mut app, &[Suggestions, Deposer]);
    // Le 2 noir est revenu en main, seule la pose suggérée reste
    assert_eq!(app.brouillon.main.len(), 1);
    assert_eq!(app.brouillon.combinaisons.len(), 1);
}

#[test]
fn no_suggestion_gives_a_message() {
    let mut app = app_avec_main(vec![std(1, Couleur::Rouge, 1), std(2, Couleur::Bleu, 5)]);
    app.appliquer(Action::Suggestions);
    assert!(app.suggestions.is_none());
    assert!(
        app.message
            .as_deref()
            .unwrap()
            .starts_with("Aucune suggestion")
    );
}

#[test]
fn duplicate_tiles_do_not_duplicate_suggestions() {
    let mut partie =
        Partie::nouvelle_avec_graine(vec!["Vous".to_string(), "Bot".to_string()], 1).unwrap();
    partie.joueurs[0].a_fait_pose_initiale = true;
    // Deux exemplaires du 7 rouge : une seule suggestion pour compléter le groupe
    partie.joueurs[0].main = vec![std(1, Couleur::Rouge, 7), std(2, Couleur::Rouge, 7)];
    partie
        .plateau
        .placer_combinaison(rummikub_core::combinaison::Combinaison::nouvelle(vec![
            std(10, Couleur::Bleu, 7),
            std(11, Couleur::Jaune, 7),
            std(12, Couleur::Noir, 7),
        ]));
    let app = App::depuis_partie(
        partie,
        vec![Siege::Humain, Siege::Ia(Adversaire::Heuristique)],
    );
    assert_eq!(
        calculer_suggestions(&app.partie, &app.brouillon)
            .coups
            .len(),
        1
    );
}

#[test]
fn suggestions_are_disabled_by_default() {
    let mut app = App::nouvelle_avec_graine(42);
    assert!(!app.suggestions_actives);
    app.appliquer(Action::Suggestions);
    assert!(app.suggestions.is_none());
    assert_eq!(
        app.message.as_deref(),
        Some("Les suggestions sont désactivées pour cette partie.")
    );
}

#[test]
fn suggestions_chain_from_a_valid_draft_before_initial_meld() {
    use Action::*;
    // Deux suites de 6 + 7 + 8 = 21 points : aucune ne suffit seule, la
    // paire fait 42. Le brouillon contient la première, la suggestion
    // complète avec la seconde.
    let mut app = app_avec_main(vec![
        std(1, Couleur::Rouge, 6),
        std(2, Couleur::Rouge, 7),
        std(3, Couleur::Rouge, 8),
        std(4, Couleur::Bleu, 6),
        std(5, Couleur::Bleu, 7),
        std(6, Couleur::Bleu, 8),
    ]);
    for id in [1, 2, 3] {
        app.brouillon.basculer_selection(id).unwrap();
    }
    app.brouillon.deposer(Cible::Nouvelle).unwrap();

    app.appliquer(Suggestions);
    let panneau = app.suggestions.as_ref().unwrap();
    assert!(panneau.depuis_brouillon);
    assert!(
        panneau
            .coups
            .iter()
            .all(|coup| matches!(coup, Coup::Poser(_)))
    );

    app.appliquer(Deposer);
    assert_eq!(
        app.brouillon.combinaisons.len(),
        2,
        "la suggestion s'ajoute"
    );
    assert_eq!(app.brouillon.points_nouvelles(), 42);
    app.appliquer(Valider);
    assert_eq!(app.message, None);
    assert_eq!(app.partie.plateau.combinaisons.len(), 2);
}

#[test]
fn invalid_draft_suggestions_restart_from_turn_start() {
    use Action::*;
    let mut app = app_avec_main(vec![
        std(1, Couleur::Rouge, 10),
        std(2, Couleur::Bleu, 10),
        std(3, Couleur::Jaune, 10),
        std(4, Couleur::Noir, 2),
    ]);
    app.brouillon.basculer_selection(4).unwrap();
    app.brouillon.deposer(Cible::Nouvelle).unwrap();
    app.appliquer(Suggestions);
    assert!(!app.suggestions.as_ref().unwrap().depuis_brouillon);
}

#[test]
fn app_from_config_seats_players_in_order() {
    use crate::config::{ConfigAdversaire, TypeAdversaire};
    let config = Config {
        nom_humain: "Clem".to_string(),
        place: crate::config::Place::Numero(0),
        adversaires: vec![
            ConfigAdversaire {
                type_adversaire: TypeAdversaire::Ismcts,
                simulations: 100,
                nom: "Iris".to_string(),
            },
            ConfigAdversaire {
                type_adversaire: TypeAdversaire::Heuristique,
                simulations: 300,
                nom: String::new(),
            },
        ],
        graine: "7".to_string(),
        suggestions: true,
    };
    let app = App::depuis_config(&config).unwrap();
    let noms: Vec<&str> = app.partie.joueurs.iter().map(|j| j.nom.as_str()).collect();
    assert_eq!(noms, vec!["Clem", "Iris", "Bot 2"]);
    assert_eq!(
        app.sieges[1],
        Siege::Ia(Adversaire::Ismcts { simulations: 100 })
    );
    assert!(app.suggestions_actives);
    // Même graine, même distribution
    let bis = App::depuis_config(&config).unwrap();
    assert_eq!(app.partie.joueurs[0].main, bis.partie.joueurs[0].main);
}

#[test]
fn menu_is_only_reachable_at_game_over() {
    let mut app = App::nouvelle_avec_graine(1);
    app.appliquer(Action::Menu);
    assert!(!app.retour_menu);
    app.partie.joueurs[1].main.clear();
    app.appliquer(Action::Menu);
    assert!(app.retour_menu);
}

#[test]
fn human_can_play_second_and_ai_opens() {
    let config = Config {
        place: crate::config::Place::Numero(1),
        graine: "3".to_string(),
        ..Config::default()
    };
    let mut app = App::depuis_config(&config).unwrap();
    assert_eq!(app.id_humain, 1);
    assert_eq!(app.vue().id_joueur, 1);
    assert!(!app.tour_humain(), "le bot joue en premier");
    app.attendre_ia();
    assert!(app.tour_humain());
    assert!(app.journal[0].starts_with("Bot 1 "), "{:?}", app.journal);
}

#[test]
fn help_opens_anytime_and_any_key_closes_it() {
    let mut app = App::nouvelle_avec_graine(42);
    app.appliquer(Action::Aide);
    assert!(app.aide_ouverte);
    // Une touche ferme l'aide sans agir : la main n'a pas bougé
    app.appliquer(Action::Piocher);
    assert!(!app.aide_ouverte);
    assert_eq!(app.partie.joueurs[0].main.len(), 14);
    // q quitte même depuis l'aide
    app.appliquer(Action::Aide);
    app.appliquer(Action::Quitter);
    assert!(app.quitter);
}
