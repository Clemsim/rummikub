//! Rendu ratatui : tout part de la vue de l'humain (`App::vue`), jamais de
//! la partie complète, pour ne rien afficher de secret.

use crate::app::App;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};
use rummikub_core::partie::VuePartie;
use rummikub_core::tuile::{Couleur, Tuile, TuileType};

/// Couleur d'affichage d'une tuile. Le noir s'affiche en gris pour rester
/// lisible sur un fond de terminal sombre.
pub fn couleur_affichage(couleur: Couleur) -> Color {
    match couleur {
        Couleur::Rouge => Color::Red,
        Couleur::Bleu => Color::Blue,
        Couleur::Jaune => Color::Yellow,
        Couleur::Noir => Color::Gray,
    }
}

/// Une tuile sous forme de span : « [ 7] » dans sa couleur, « [ J] » en
/// magenta pour un joker.
pub fn span_tuile(tuile: &Tuile) -> Span<'static> {
    let (texte, couleur) = match tuile.Type {
        TuileType::Standard { couleur, valeur } => {
            (format!("[{valeur:>2}]"), couleur_affichage(couleur))
        }
        TuileType::Joker => ("[ J]".to_string(), Color::Magenta),
    };
    Span::styled(texte, Style::new().fg(couleur).add_modifier(Modifier::BOLD))
}

/// Ordre d'affichage de la main : par couleur puis valeur, jokers à la fin
pub fn trier_main(main: &mut [Tuile]) {
    main.sort_by_key(|tuile| match tuile.Type {
        TuileType::Standard { couleur, valeur } => (0, Some(couleur), valeur),
        TuileType::Joker => (1, None, 0),
    });
}

/// Une suite de tuiles séparées par un espace (permet le retour à la ligne)
fn spans_tuiles<'a>(tuiles: impl IntoIterator<Item = &'a Tuile>) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    for (i, tuile) in tuiles.into_iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw(" "));
        }
        spans.push(span_tuile(tuile));
    }
    spans
}

/// Dessine l'écran de jeu complet
pub fn dessiner(frame: &mut Frame, app: &App) {
    let vue = app.vue();
    let [zone_joueurs, zone_plateau, zone_main, zone_aide] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(5),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    dessiner_joueurs(frame, zone_joueurs, &vue);
    dessiner_plateau(frame, zone_plateau, &vue);
    dessiner_main(frame, zone_main, &vue);
    frame.render_widget(
        Line::from(" q quitter").style(Style::new().dark_gray()),
        zone_aide,
    );
}

/// Barre du haut : chaque joueur avec la taille de sa main, le joueur
/// courant mis en avant, puis la pioche
fn dessiner_joueurs(frame: &mut Frame, zone: Rect, vue: &VuePartie) {
    let mut spans = Vec::new();
    for joueur in &vue.joueurs {
        let courant = joueur.id == vue.joueurs[vue.index_joueur_courant].id;
        let marque = if courant { "▶ " } else { "  " };
        let pose = if joueur.a_fait_pose_initiale {
            " ✓"
        } else {
            ""
        };
        let texte = format!("{marque}{} ({}){pose}", joueur.nom, joueur.taille_main);
        let style = if courant {
            Style::new().bold().reversed()
        } else {
            Style::new()
        };
        spans.push(Span::styled(texte, style));
        spans.push(Span::raw("   "));
    }
    spans.push(Span::raw(format!("Pioche : {}", vue.taille_pioche)));
    frame.render_widget(
        Paragraph::new(Line::from(spans)).block(Block::bordered().title(" Rummikub ")),
        zone,
    );
}

/// Le plateau : une combinaison par ligne, numérotée
fn dessiner_plateau(frame: &mut Frame, zone: Rect, vue: &VuePartie) {
    let lignes: Vec<Line> = if vue.plateau.combinaisons.is_empty() {
        vec![Line::from("Le plateau est vide.").style(Style::new().dark_gray().italic())]
    } else {
        vue.plateau
            .combinaisons
            .iter()
            .enumerate()
            .map(|(i, combinaison)| {
                let mut spans = vec![Span::styled(
                    format!("{:>2} │ ", i + 1),
                    Style::new().dark_gray(),
                )];
                spans.extend(spans_tuiles(&combinaison.Tuiles));
                Line::from(spans)
            })
            .collect()
    };
    frame.render_widget(
        Paragraph::new(lignes).block(Block::bordered().title(" Plateau ")),
        zone,
    );
}

/// La main de l'humain, triée par couleur puis valeur
fn dessiner_main(frame: &mut Frame, zone: Rect, vue: &VuePartie) {
    let mut main = vue.joueurs[vue.id_joueur].main.clone().unwrap_or_default();
    trier_main(&mut main);
    let titre = format!(" Votre main ({}) ", main.len());
    frame.render_widget(
        Paragraph::new(Line::from(spans_tuiles(&main)))
            .wrap(Wrap { trim: true })
            .block(Block::bordered().title(titre)),
        zone,
    );
}

#[cfg(test)]
mod tests;
