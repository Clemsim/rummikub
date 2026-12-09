use super::*;
use crate::adversaires::Adversaire;
use crate::app::Siege;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use rummikub_core::combinaison::Combinaison;
use rummikub_core::partie::Partie;

/// Rend l'application dans un terminal factice et renvoie l'écran en texte
fn rendre(app: &App, largeur: u16, hauteur: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(largeur, hauteur)).unwrap();
    terminal.draw(|frame| dessiner(frame, app)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..hauteur)
        .map(|y| {
            (0..largeur)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn sieges() -> Vec<Siege> {
    vec![Siege::Humain, Siege::Ia(Adversaire::Heuristique)]
}

/// Partie à mains imposées, pour un rendu prévisible
fn partie_imposee() -> Partie {
    let mut partie =
        Partie::nouvelle_avec_graine(vec!["Vous".to_string(), "Bot".to_string()], 1).unwrap();
    partie.joueurs[0].main = vec![
        Tuile::nouveau_joker(52),
        Tuile::nouvelle_standard(10, Couleur::Bleu, 12),
        Tuile::nouvelle_standard(1, Couleur::Rouge, 3),
    ];
    partie.joueurs[1].main = vec![Tuile::nouvelle_standard(99, Couleur::Noir, 13); 5];
    partie
}

#[test]
fn tile_spans_show_value_and_joker() {
    assert_eq!(
        span_tuile(&Tuile::nouvelle_standard(0, Couleur::Rouge, 7)).content,
        "[ 7]"
    );
    assert_eq!(span_tuile(&Tuile::nouveau_joker(1)).content, "[ J]");
    assert_eq!(
        span_tuile(&Tuile::nouvelle_standard(0, Couleur::Bleu, 7))
            .style
            .fg,
        Some(Color::Blue)
    );
}

#[test]
fn screen_shows_own_hand_and_opponent_count_only() {
    let app = App::depuis_partie(partie_imposee(), sieges());
    let ecran = rendre(&app, 80, 20);
    assert!(ecran.contains("Votre main (3)"));
    assert!(ecran.contains("[ 3] [12] [ J]"));
    assert!(ecran.contains("Bot (5)"));
    // La main adverse (des 13) n'apparaît nulle part
    assert!(!ecran.contains("[13]"));
    // Pendant le tour de l'humain, le plateau vide propose d'y créer une combinaison
    assert!(ecran.contains("+ nouvelle combinaison"));
}

#[test]
fn board_melds_are_numbered() {
    let mut partie = partie_imposee();
    partie
        .plateau
        .placer_combinaison(Combinaison::nouvelle(vec![
            Tuile::nouvelle_standard(20, Couleur::Jaune, 4),
            Tuile::nouvelle_standard(21, Couleur::Jaune, 5),
            Tuile::nouvelle_standard(22, Couleur::Jaune, 6),
        ]));
    let ecran = rendre(&App::depuis_partie(partie, sieges()), 80, 20);
    assert!(ecran.contains(" 1 │ [ 4] [ 5] [ 6]"));
}

#[test]
fn status_line_shows_turn_and_journal_shows_moves() {
    let mut app = App::depuis_partie(partie_imposee(), sieges());
    assert!(rendre(&app, 90, 20).contains("À vous de jouer"));
    app.journal.push("Bot pioche".to_string());
    app.partie.index_joueur_courant = 1;
    let ecran = rendre(&app, 90, 20);
    assert!(ecran.contains("Bot réfléchit…"));
    assert!(ecran.contains("Bot pioche"));
}

#[test]
fn end_popup_shows_winner_and_hand_values() {
    let mut partie = partie_imposee();
    partie.joueurs[1].main.clear();
    let ecran = rendre(&App::depuis_partie(partie, sieges()), 90, 24);
    assert!(ecran.contains("Bot gagne !"));
    // 3 + 12 + joker (30) = 45
    assert!(ecran.contains("Vous : 45 points en main"));
    assert!(ecran.contains("n nouvelle partie"));
}

#[test]
fn long_journal_entries_wrap_with_indent() {
    assert_eq!(couper("Bot pioche", 20), vec!["Bot pioche"]);
    assert_eq!(
        couper("Bot pose 5 rouge, 5 bleu, 5 jaune", 16),
        vec!["Bot pose 5", "  rouge, 5 bleu,", "  5 jaune"]
    );
}

#[test]
fn hand_lines_never_split_a_tile() {
    let spans = |n| vec![span_tuile(&Tuile::nouvelle_standard(0, Couleur::Rouge, 8)); n];
    // 14 colonnes tiennent exactement 3 tuiles : 4 + 1 + 4 + 1 + 4
    let lignes = lignes_de_tuiles(spans(7), 14);
    assert_eq!(lignes.len(), 3);
    assert_eq!(lignes[0].to_string(), "[ 8] [ 8] [ 8]");
    assert_eq!(lignes[2].to_string(), "[ 8]");
    // Une colonne de moins : plus que 2 tuiles par ligne
    assert_eq!(lignes_de_tuiles(spans(7), 13).len(), 4);
    // Main vide : une ligne vide, la zone garde sa hauteur minimale
    assert_eq!(lignes_de_tuiles(spans(0), 14).len(), 1);
}

#[test]
fn draft_shows_new_meld_row_initial_counter_and_validity() {
    let mut partie = partie_imposee();
    partie.joueurs[0].main = vec![
        Tuile::nouvelle_standard(1, Couleur::Rouge, 10),
        Tuile::nouvelle_standard(2, Couleur::Bleu, 10),
        Tuile::nouvelle_standard(3, Couleur::Jaune, 10),
        Tuile::nouvelle_standard(4, Couleur::Noir, 2),
    ];
    let mut app = App::depuis_partie(partie, sieges());
    let ecran = rendre(&app, 100, 20);
    assert!(ecran.contains("+ nouvelle combinaison"));
    assert!(ecran.contains("pose initiale : 0 / 30 pts"));

    // Trois 10 dans une nouvelle combinaison : valide, 30 points
    for id in [1, 2, 3] {
        app.brouillon.basculer_selection(id).unwrap();
    }
    app.brouillon
        .deposer(crate::brouillon::Cible::Nouvelle)
        .unwrap();
    let ecran = rendre(&app, 100, 20);
    assert!(ecran.contains(" 1 │ [10] [10] [10]  ✓ 30"), "{ecran}");
    assert!(ecran.contains("pose initiale : 30 / 30 pts"));

    // Une combinaison invalide est marquée
    app.brouillon.basculer_selection(4).unwrap();
    app.brouillon
        .deposer(crate::brouillon::Cible::Nouvelle)
        .unwrap();
    assert!(rendre(&app, 100, 20).contains(" 2 │ [ 2]  ✗"));
}

#[test]
fn suggestions_panel_lists_moves_with_points() {
    let mut partie = partie_imposee();
    partie.joueurs[0].main = vec![
        Tuile::nouvelle_standard(1, Couleur::Rouge, 10),
        Tuile::nouvelle_standard(2, Couleur::Bleu, 10),
        Tuile::nouvelle_standard(3, Couleur::Jaune, 10),
    ];
    let mut app = App::depuis_partie(partie, sieges()).avec_suggestions(true);
    app.appliquer(crate::app::Action::Suggestions);
    let ecran = rendre(&app, 100, 24);
    assert!(ecran.contains("Suggestions (1)"), "{ecran}");
    assert!(
        ecran.contains("Poser     [10] [10] [10]   30 pts"),
        "{ecran}"
    );
    assert!(ecran.contains("entrée appliquer au brouillon"));
}

#[test]
fn suggestion_key_is_listed_only_when_enabled() {
    let app = App::depuis_partie(partie_imposee(), sieges());
    assert!(!rendre(&app, 160, 20).contains("? suggestions"));
    let app = App::depuis_partie(partie_imposee(), sieges()).avec_suggestions(true);
    assert!(rendre(&app, 160, 20).contains("? suggestions"));
}

#[test]
fn config_screen_lists_fields_and_shows_active_choice() {
    use crate::config::{ActionConfig, Config, EcranConfig};
    let mut ecran = EcranConfig::nouveau(Config::default());
    let mut terminal = Terminal::new(TestBackend::new(90, 24)).unwrap();
    terminal
        .draw(|frame| dessiner_config(frame, &ecran))
        .unwrap();
    let texte = |terminal: &Terminal<TestBackend>| {
        let buffer = terminal.backend().buffer();
        (0..24)
            .map(|y| (0..90).map(|x| buffer[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let ecran_texte = texte(&terminal);
    for attendu in [
        "Votre nom",
        "Adversaire 1",
        "Heuristique",
        "Graine",
        "aléatoire",
        "Suggestions (?)",
        "[ Lancer la partie ]",
    ] {
        assert!(
            ecran_texte.contains(attendu),
            "{attendu} absent :\n{ecran_texte}"
        );
    }
    // Remonter sur « Suggestions » : la valeur active s'encadre de ◀ ▶
    ecran.appliquer(ActionConfig::Haut);
    terminal
        .draw(|frame| dessiner_config(frame, &ecran))
        .unwrap();
    assert!(texte(&terminal).contains("◀ non ▶"));
}

#[test]
fn help_screen_lists_keys_and_legend() {
    let mut app = App::depuis_partie(partie_imposee(), sieges());
    app.appliquer(crate::app::Action::Aide);
    let ecran = rendre(&app, 100, 44);
    for attendu in [
        "Aide",
        "valider le tour",
        "couper la combinaison",
        "désactivées",
        "Légende",
        "tuile sélectionnée",
        "une touche pour fermer",
    ] {
        assert!(ecran.contains(attendu), "{attendu} absent :\n{ecran}");
    }
}

#[test]
fn help_screen_compacts_in_a_short_terminal() {
    let mut app = App::depuis_partie(partie_imposee(), sieges());
    app.appliquer(crate::app::Action::Aide);
    let ecran = rendre(&app, 100, 30);
    assert!(ecran.contains("Déplacement"));
    assert!(ecran.contains("une touche pour fermer"), "{ecran}");
}
