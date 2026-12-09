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
fn hand_is_sorted_by_color_then_value_jokers_last() {
    let mut main = partie_imposee().joueurs[0].main.clone();
    trier_main(&mut main);
    let ids: Vec<u8> = main.iter().map(|t| t.id).collect();
    assert_eq!(ids, vec![1, 10, 52]);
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
    assert!(ecran.contains("Le plateau est vide."));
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
    let tuiles = vec![Tuile::nouvelle_standard(0, Couleur::Rouge, 8); 7];
    // 14 colonnes tiennent exactement 3 tuiles : 4 + 1 + 4 + 1 + 4
    let lignes = lignes_de_tuiles(&tuiles, 14);
    assert_eq!(lignes.len(), 3);
    assert_eq!(lignes[0].to_string(), "[ 8] [ 8] [ 8]");
    assert_eq!(lignes[2].to_string(), "[ 8]");
    // Une colonne de moins : plus que 2 tuiles par ligne
    assert_eq!(lignes_de_tuiles(&tuiles, 13).len(), 4);
    // Main vide : une ligne vide, la zone garde sa hauteur minimale
    assert_eq!(lignes_de_tuiles(&[], 14).len(), 1);
}
