//! Rendu ratatui : tout part de la vue de l'humain (`App::vue`), jamais de
//! la partie complète, pour ne rien afficher de secret.

use crate::app::{App, FinDePartie, Issue};
use ratatui::Frame;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};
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
    let mut main = vue.joueurs[vue.id_joueur].main.clone().unwrap_or_default();
    trier_main(&mut main);
    let lignes_main = lignes_de_tuiles(&main, frame.area().width.saturating_sub(2));
    let [zone_joueurs, zone_centre, zone_main, zone_etat] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(lignes_main.len() as u16 + 2),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let [zone_plateau, zone_journal] =
        Layout::horizontal([Constraint::Min(30), Constraint::Length(42)]).areas(zone_centre);

    dessiner_joueurs(frame, zone_joueurs, &vue);
    dessiner_plateau(frame, zone_plateau, &vue);
    dessiner_journal(frame, zone_journal, &app.journal);
    dessiner_main(frame, zone_main, main.len(), lignes_main);
    frame.render_widget(ligne_etat(app), zone_etat);

    if let Some(fin) = app.fin_de_partie() {
        dessiner_fin(frame, &fin);
    }
}

/// Ligne du bas : erreur, message, état du tour, puis les touches utiles
fn ligne_etat(app: &App) -> Line<'static> {
    let (etat, style) = if let Some(erreur) = &app.erreur_ia {
        (erreur.clone(), Style::new().red().bold())
    } else if let Some(message) = &app.message {
        (message.clone(), Style::new().yellow())
    } else if app.fin_de_partie().is_some() {
        ("Partie terminée".to_string(), Style::new().bold())
    } else if app.tour_humain() {
        ("À vous de jouer".to_string(), Style::new().green().bold())
    } else {
        (
            format!("{} réfléchit…", app.nom_joueur_courant()),
            Style::new().italic(),
        )
    };
    let touches = if app.fin_de_partie().is_some() || app.erreur_ia.is_some() {
        "n nouvelle partie · q quitter"
    } else {
        "p piocher · q quitter"
    };
    Line::from(vec![
        Span::styled(format!(" {etat}"), style),
        Span::styled(format!("   {touches}"), Style::new().dark_gray()),
    ])
}

/// Le journal : les derniers coups, le plus récent en bas. Les entrées
/// longues passent à la ligne (avec un retrait) avant de garder les
/// dernières lignes qui tiennent.
fn dessiner_journal(frame: &mut Frame, zone: Rect, journal: &[String]) {
    // Bordures retirées de la place disponible
    let largeur = zone.width.saturating_sub(2) as usize;
    let visibles = zone.height.saturating_sub(2) as usize;
    let lignes: Vec<String> = journal
        .iter()
        .flat_map(|entree| couper(entree, largeur))
        .collect();
    let debut = lignes.len().saturating_sub(visibles);
    let lignes: Vec<Line> = lignes[debut..]
        .iter()
        .map(|ligne| Line::from(ligne.clone()))
        .collect();
    frame.render_widget(
        Paragraph::new(lignes).block(Block::bordered().title(" Journal ")),
        zone,
    );
}

/// Coupe un texte en lignes d'au plus `largeur` caractères, aux espaces ;
/// les lignes de continuation sont décalées de deux espaces. Un mot plus
/// long que la ligne reste entier (il sera tronqué à l'affichage).
pub fn couper(texte: &str, largeur: usize) -> Vec<String> {
    const RETRAIT: &str = "  ";
    let mut lignes = Vec::new();
    let mut courante = String::new();
    for mot in texte.split(' ') {
        let longueur = courante.chars().count();
        if longueur > 0 && longueur + 1 + mot.chars().count() > largeur {
            lignes.push(std::mem::replace(&mut courante, RETRAIT.to_string()));
        } else if longueur > 0 && courante != RETRAIT {
            courante.push(' ');
        }
        courante.push_str(mot);
    }
    lignes.push(courante);
    lignes
}

/// Fenêtre centrée de fin de partie : issue et valeur des mains
fn dessiner_fin(frame: &mut Frame, fin: &FinDePartie) {
    let titre = match &fin.issue {
        Issue::Victoire(id) => format!("{} gagne !", fin.valeurs_mains[*id].0),
        Issue::Nulle => "Partie nulle".to_string(),
    };
    let mut lignes = vec![
        Line::from(titre).style(Style::new().bold()).centered(),
        Line::from(""),
    ];
    for (nom, valeur) in &fin.valeurs_mains {
        lignes.push(Line::from(format!("{nom} : {valeur} points en main")).centered());
    }
    lignes.push(Line::from(""));
    lignes.push(
        Line::from("n nouvelle partie · q quitter")
            .style(Style::new().dark_gray())
            .centered(),
    );

    let hauteur = lignes.len() as u16 + 2;
    let [zone] = Layout::vertical([Constraint::Length(hauteur)])
        .flex(Flex::Center)
        .areas(frame.area());
    let [zone] = Layout::horizontal([Constraint::Length(44)])
        .flex(Flex::Center)
        .areas(zone);
    frame.render_widget(Clear, zone);
    frame.render_widget(
        Paragraph::new(lignes).block(Block::bordered().title(" Fin de partie ")),
        zone,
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

/// Les tuiles réparties en lignes d'au plus `largeur` colonnes, sans jamais
/// couper une tuile (« [ 8] » fait 4 colonnes, plus un espace entre deux).
/// Toujours au moins une ligne, même vide.
pub fn lignes_de_tuiles(tuiles: &[Tuile], largeur: u16) -> Vec<Line<'static>> {
    let par_ligne = ((largeur as usize + 1) / 5).max(1);
    let mut lignes: Vec<Line> = tuiles
        .chunks(par_ligne)
        .map(|morceau| Line::from(spans_tuiles(morceau)))
        .collect();
    if lignes.is_empty() {
        lignes.push(Line::default());
    }
    lignes
}

/// La main de l'humain, déjà triée et découpée en lignes
fn dessiner_main(frame: &mut Frame, zone: Rect, taille: usize, lignes: Vec<Line<'static>>) {
    let titre = format!(" Votre main ({taille}) ");
    frame.render_widget(
        Paragraph::new(lignes).block(Block::bordered().title(titre)),
        zone,
    );
}

#[cfg(test)]
mod tests;
