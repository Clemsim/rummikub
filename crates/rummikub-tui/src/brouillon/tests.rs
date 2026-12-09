use super::*;
use rummikub_core::partie::Partie;
use rummikub_core::tuile::Couleur;

fn std(id: u8, couleur: Couleur, valeur: u8) -> Tuile {
    Tuile::nouvelle_standard(id, couleur, valeur)
}

/// Partie à deux, main et plateau imposés, vue depuis le joueur 0
fn brouillon(main: Vec<Tuile>, plateau: Vec<Vec<Tuile>>, pose_faite: bool) -> Brouillon {
    let mut partie =
        Partie::nouvelle_avec_graine(vec!["Vous".to_string(), "Bot".to_string()], 1).unwrap();
    partie.joueurs[0].main = main;
    partie.joueurs[0].a_fait_pose_initiale = pose_faite;
    for tuiles in plateau {
        partie
            .plateau
            .placer_combinaison(Combinaison::nouvelle(tuiles));
    }
    Brouillon::depuis_vue(&partie.vue_pour(0).unwrap(), Tri::Couleur)
}

fn ids(tuiles: &[Tuile]) -> Vec<u8> {
    tuiles.iter().map(|t| t.id).collect()
}

fn selectionner(b: &mut Brouillon, liste: &[u8]) {
    for id in liste {
        b.basculer_selection(*id).unwrap();
    }
}

#[test]
fn initial_meld_from_hand_becomes_a_poser_submission() {
    let mut b = brouillon(
        vec![
            std(1, Couleur::Rouge, 10),
            std(2, Couleur::Bleu, 10),
            std(3, Couleur::Jaune, 10),
            std(4, Couleur::Noir, 2),
        ],
        vec![],
        false,
    );
    selectionner(&mut b, &[1, 2, 3]);
    assert_eq!(b.deposer(Cible::Nouvelle), Ok(Some(0)));
    assert_eq!(ids(&b.main), vec![4]);
    assert_eq!(b.points_nouvelles(), 30);
    assert!(b.est_modifie());
    let Ok(Soumission::Poser(combinaisons)) = b.soumission() else {
        panic!("{:?}", b.soumission());
    };
    assert_eq!(combinaisons.len(), 1);
}

#[test]
fn initial_meld_under_thirty_points_is_refused_locally() {
    let mut b = brouillon(
        vec![
            std(1, Couleur::Rouge, 3),
            std(2, Couleur::Bleu, 3),
            std(3, Couleur::Jaune, 3),
        ],
        vec![],
        false,
    );
    selectionner(&mut b, &[1, 2, 3]);
    b.deposer(Cible::Nouvelle).unwrap();
    assert_eq!(
        b.soumission(),
        Err("Pose initiale : 9 points, il en faut au moins 30.".to_string())
    );
}

#[test]
fn board_is_locked_before_initial_meld() {
    let mut b = brouillon(
        vec![std(1, Couleur::Rouge, 7)],
        vec![vec![
            std(10, Couleur::Bleu, 7),
            std(11, Couleur::Jaune, 7),
            std(12, Couleur::Noir, 7),
        ]],
        false,
    );
    assert!(b.est_verrouillee(0));
    assert!(b.basculer_selection(10).is_err());
    b.basculer_selection(1).unwrap();
    assert!(b.deposer(Cible::Combinaison(0)).is_err());
    assert!(b.couper(0, 1).is_err());
    // Rien n'a bougé
    assert!(!b.est_modifie());
    assert_eq!(ids(&b.main), vec![1]);
}

#[test]
fn after_initial_meld_extending_a_meld_submits_the_whole_board() {
    let mut b = brouillon(
        vec![std(1, Couleur::Rouge, 7), std(2, Couleur::Rouge, 1)],
        vec![vec![
            std(10, Couleur::Bleu, 7),
            std(11, Couleur::Jaune, 7),
            std(12, Couleur::Noir, 7),
        ]],
        true,
    );
    assert!(!b.est_verrouillee(0));
    b.basculer_selection(1).unwrap();
    assert_eq!(b.deposer(Cible::Combinaison(0)), Ok(Some(0)));
    // Groupe rangé par couleur : Rouge, Bleu, Jaune, Noir
    assert_eq!(ids(&b.combinaisons[0].Tuiles), vec![1, 10, 11, 12]);
    assert_eq!(ids(&b.tuiles_posees()), vec![1]);
    assert!(matches!(b.soumission(), Ok(Soumission::Plateau(c)) if c.len() == 1));
}

#[test]
fn board_tiles_cannot_go_to_hand_but_own_tiles_can() {
    let mut b = brouillon(
        vec![std(1, Couleur::Rouge, 7)],
        vec![vec![
            std(10, Couleur::Bleu, 7),
            std(11, Couleur::Jaune, 7),
            std(12, Couleur::Noir, 7),
        ]],
        true,
    );
    b.basculer_selection(10).unwrap();
    assert!(b.deposer(Cible::Main).is_err());
    b.vider_selection();

    b.basculer_selection(1).unwrap();
    b.deposer(Cible::Combinaison(0)).unwrap();
    b.basculer_selection(1).unwrap();
    assert_eq!(b.deposer(Cible::Main), Ok(None));
    assert_eq!(ids(&b.main), vec![1]);
    assert!(!b.est_modifie());
}

#[test]
fn emptied_melds_disappear_and_target_index_follows() {
    // Deux combinaisons ; on vide la première dans la seconde
    let mut b = brouillon(
        vec![std(1, Couleur::Rouge, 13)],
        vec![
            vec![
                std(10, Couleur::Bleu, 1),
                std(11, Couleur::Bleu, 2),
                std(12, Couleur::Bleu, 3),
            ],
            vec![
                std(20, Couleur::Bleu, 4),
                std(21, Couleur::Bleu, 5),
                std(22, Couleur::Bleu, 6),
            ],
        ],
        true,
    );
    selectionner(&mut b, &[10, 11, 12]);
    assert_eq!(b.deposer(Cible::Combinaison(1)), Ok(Some(0)));
    assert_eq!(b.combinaisons.len(), 1);
    assert_eq!(ids(&b.combinaisons[0].Tuiles), vec![10, 11, 12, 20, 21, 22]);
}

#[test]
fn split_creates_a_meld_right_after() {
    let mut b = brouillon(
        vec![std(1, Couleur::Rouge, 1)],
        vec![(1..=6).map(|v| std(10 + v, Couleur::Bleu, v)).collect()],
        true,
    );
    b.couper(0, 3).unwrap();
    assert_eq!(b.combinaisons.len(), 2);
    assert_eq!(ids(&b.combinaisons[0].Tuiles), vec![11, 12, 13]);
    assert_eq!(ids(&b.combinaisons[1].Tuiles), vec![14, 15, 16]);
    assert!(b.couper(0, 0).is_err());
    // Couper sans poser de tuile : la validation demande une tuile de la main
    assert_eq!(
        b.soumission(),
        Err("Posez au moins une tuile de votre main, ou piochez (p).".to_string())
    );
}

#[test]
fn invalid_meld_blocks_submission_with_its_number() {
    let mut b = brouillon(
        vec![std(1, Couleur::Rouge, 1), std(2, Couleur::Bleu, 9)],
        vec![vec![
            std(10, Couleur::Bleu, 7),
            std(11, Couleur::Jaune, 7),
            std(12, Couleur::Noir, 7),
        ]],
        true,
    );
    selectionner(&mut b, &[1, 2]);
    b.deposer(Cible::Nouvelle).unwrap();
    assert_eq!(
        b.soumission(),
        Err("La combinaison n°2 est invalide.".to_string())
    );
}

#[test]
fn deposit_without_selection_is_refused() {
    let mut b = brouillon(vec![std(1, Couleur::Rouge, 1)], vec![], true);
    assert!(b.deposer(Cible::Nouvelle).is_err());
}

#[test]
fn hand_sort_modes() {
    let mut b = brouillon(
        vec![
            Tuile::nouveau_joker(52),
            std(1, Couleur::Bleu, 2),
            std(2, Couleur::Rouge, 5),
            std(3, Couleur::Rouge, 2),
        ],
        vec![],
        false,
    );
    assert_eq!(ids(&b.main), vec![3, 2, 1, 52]);
    b.trier(Tri::Valeur);
    assert_eq!(ids(&b.main), vec![3, 1, 2, 52]);
    assert_eq!(Tri::Valeur.suivant(), Tri::Couleur);
}

#[test]
fn runs_are_arranged_with_jokers_in_gaps() {
    let mut suite = Combinaison::nouvelle(vec![
        std(3, Couleur::Bleu, 10),
        Tuile::nouveau_joker(52),
        std(1, Couleur::Bleu, 8),
    ]);
    ranger(&mut suite);
    assert_eq!(ids(&suite.Tuiles), vec![1, 52, 3]);

    // Joker en trop : après la suite, ou avant si elle finit à 13
    let mut fin = Combinaison::nouvelle(vec![
        Tuile::nouveau_joker(52),
        std(1, Couleur::Bleu, 12),
        std(2, Couleur::Bleu, 13),
    ]);
    ranger(&mut fin);
    assert_eq!(ids(&fin.Tuiles), vec![52, 1, 2]);
}

#[test]
fn applying_a_meld_suggestion_moves_hand_tiles_to_new_melds() {
    let mut b = brouillon(
        vec![
            std(1, Couleur::Rouge, 10),
            std(2, Couleur::Bleu, 10),
            std(3, Couleur::Jaune, 10),
            std(4, Couleur::Noir, 2),
        ],
        vec![],
        false,
    );
    let coup = Coup::Poser(vec![Combinaison::nouvelle(vec![
        std(3, Couleur::Jaune, 10),
        std(1, Couleur::Rouge, 10),
        std(2, Couleur::Bleu, 10),
    ])]);
    b.appliquer_coup(&coup).unwrap();
    assert_eq!(ids(&b.main), vec![4]);
    // Rangée par couleur
    assert_eq!(ids(&b.combinaisons[0].Tuiles), vec![1, 2, 3]);
    assert!(matches!(b.soumission(), Ok(Soumission::Poser(_))));
}

#[test]
fn applying_a_manipulation_replaces_the_board() {
    let mut b = brouillon(
        vec![std(1, Couleur::Rouge, 7), std(2, Couleur::Rouge, 1)],
        vec![vec![
            std(10, Couleur::Bleu, 7),
            std(11, Couleur::Jaune, 7),
            std(12, Couleur::Noir, 7),
        ]],
        true,
    );
    let coup = Coup::Manipuler(vec![Combinaison::nouvelle(vec![
        std(10, Couleur::Bleu, 7),
        std(11, Couleur::Jaune, 7),
        std(12, Couleur::Noir, 7),
        std(1, Couleur::Rouge, 7),
    ])]);
    b.appliquer_coup(&coup).unwrap();
    assert_eq!(ids(&b.main), vec![2]);
    assert_eq!(ids(&b.combinaisons[0].Tuiles), vec![1, 10, 11, 12]);
    assert!(matches!(b.soumission(), Ok(Soumission::Plateau(_))));
}

#[test]
fn suggestion_with_foreign_tile_is_refused() {
    let mut b = brouillon(vec![std(1, Couleur::Rouge, 7)], vec![], true);
    let coup = Coup::Poser(vec![Combinaison::nouvelle(vec![std(99, Couleur::Bleu, 7)])]);
    assert!(b.appliquer_coup(&coup).is_err());
    assert!(b.appliquer_coup(&Coup::Piocher).is_err());
    assert!(!b.est_modifie());
}
