//! Rendu ratatui : tout part de la vue de l'humain (`App::vue`) et de son
//! brouillon, jamais de la partie complète, pour ne rien afficher de secret.

use crate::app::{App, FinDePartie, Issue, Suggestions, Zone};
use crate::brouillon::{Brouillon, POINTS_POSE_INITIALE, ranger};
use crate::config::{Champ, EcranConfig, TypeAdversaire};
use ratatui::Frame;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph, Wrap};
use rummikub_core::combinaison::Combinaison;
use rummikub_core::coups::Coup;
use rummikub_core::partie::VuePartie;
use rummikub_core::tuile::{Couleur, Tuile, TuileType};

/// Couleur d'affichage d'une tuile. Le noir prend la couleur de texte par
/// défaut du terminal : noir sur un thème clair, clair sur un thème sombre.
pub fn couleur_affichage(couleur: Couleur) -> Color {
    match couleur {
        Couleur::Rouge => Color::Red,
        Couleur::Bleu => Color::Blue,
        Couleur::Jaune => Color::Yellow,
        Couleur::Noir => Color::Reset,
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

/// État d'affichage d'une tuile dans le brouillon
#[derive(Debug, Clone, Copy, Default)]
struct Marques {
    /// Sous le curseur : vidéo inverse
    curseur: bool,
    /// Sélectionnée : fond gris
    selection: bool,
    /// Posée depuis la main pendant ce tour : soulignée
    posee: bool,
    /// Combinaison verrouillée : atténuée
    attenuee: bool,
}

fn span_tuile_marquee(tuile: &Tuile, marques: Marques) -> Span<'static> {
    let mut span = span_tuile(tuile);
    if marques.selection {
        span = span.bg(Color::DarkGray);
    }
    if marques.curseur {
        span = span.add_modifier(Modifier::REVERSED);
    }
    if marques.posee {
        span = span.add_modifier(Modifier::UNDERLINED);
    }
    if marques.attenuee {
        span = span.add_modifier(Modifier::DIM);
    }
    span
}

/// Des spans de tuiles séparés par un espace
fn espacer(spans: impl IntoIterator<Item = Span<'static>>) -> Vec<Span<'static>> {
    let mut resultat = Vec::new();
    for (i, span) in spans.into_iter().enumerate() {
        if i > 0 {
            resultat.push(Span::raw(" "));
        }
        resultat.push(span);
    }
    resultat
}

/// Dessine l'écran de jeu complet
pub fn dessiner(frame: &mut Frame, app: &App) {
    let vue = app.vue();
    let edition = app.tour_humain();
    let spans_main: Vec<Span> = app
        .brouillon
        .main
        .iter()
        .enumerate()
        .map(|(i, tuile)| {
            span_tuile_marquee(
                tuile,
                Marques {
                    curseur: edition && app.curseur.zone == Zone::Main && app.curseur.colonne == i,
                    selection: app.brouillon.est_selectionnee(tuile.id),
                    ..Marques::default()
                },
            )
        })
        .collect();
    let lignes_main = lignes_de_tuiles(spans_main, frame.area().width.saturating_sub(2));
    let [zone_joueurs, zone_centre, zone_main, zone_etat] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(lignes_main.len() as u16 + 2),
        // État + touches, qui passent sur deux lignes si le terminal est étroit
        Constraint::Length(3),
    ])
    .areas(frame.area());
    let [zone_plateau, zone_journal] =
        Layout::horizontal([Constraint::Min(30), Constraint::Length(42)]).areas(zone_centre);

    dessiner_joueurs(frame, zone_joueurs, &vue);
    dessiner_plateau(frame, zone_plateau, app);
    dessiner_journal(frame, zone_journal, &app.journal);
    let titre = format!(
        " Votre main ({}) — tri par {} ",
        app.brouillon.main.len(),
        match app.brouillon.tri {
            crate::brouillon::Tri::Couleur => "couleur",
            crate::brouillon::Tri::Valeur => "valeur",
        }
    );
    frame.render_widget(
        Paragraph::new(lignes_main).block(Block::bordered().title(titre)),
        zone_main,
    );
    frame.render_widget(
        Paragraph::new(lignes_etat(app)).wrap(Wrap { trim: false }),
        zone_etat,
    );

    if let Some(suggestions) = &app.suggestions {
        dessiner_suggestions(frame, app, suggestions);
    }
    if let Some(fin) = app.fin_de_partie() {
        dessiner_fin(frame, &fin);
    }
    if app.aide_ouverte {
        dessiner_aide(frame, app.suggestions_actives);
    }
}

/// L'écran d'aide : toutes les touches, par thème, et la légende des
/// marques visuelles (avec de vraies tuiles d'exemple)
fn dessiner_aide(frame: &mut Frame, suggestions_actives: bool) {
    let titre = |texte: &str| {
        Line::from(Span::styled(
            texte.to_string(),
            Style::new().bold().underlined(),
        ))
    };
    let touche = |touche: &str, effet: &str| {
        Line::from(vec![
            Span::styled(format!("  {touche:<10}"), Style::new().cyan()),
            Span::raw(effet.to_string()),
        ])
    };
    let exemple = Tuile::nouvelle_standard(0, Couleur::Rouge, 7);
    let legende = |marques: Marques, effet: &str| {
        Line::from(vec![
            Span::raw("  "),
            span_tuile_marquee(&exemple, marques),
            Span::raw(format!("      {effet}")),
        ])
    };

    let mut lignes = vec![
        titre("Déplacement"),
        touche("←↑↓→", "déplacer le curseur (↑ depuis la main : plateau)"),
        touche("tab", "passer du plateau à la main et inversement"),
        Line::from(""),
        titre("Brouillon du tour"),
        touche("espace", "sélectionner ou désélectionner une tuile"),
        touche(
            "entrée",
            "déposer la sélection sous le curseur : combinaison,",
        ),
        touche("", "« + nouvelle combinaison » ou main"),
        touche("x", "couper la combinaison avant la tuile pointée"),
        touche("s", "trier la main par couleur ou par valeur"),
        touche("échap", "vider la sélection, puis annuler le brouillon"),
    ];
    lignes.push(if suggestions_actives {
        touche("?", "suggestions : entrée applique, elles s'enchaînent")
    } else {
        touche("?", "suggestions (désactivées : option du menu)")
    });
    lignes.extend([
        Line::from(""),
        titre("Tour"),
        touche("v", "valider le tour"),
        touche("p", "piocher (termine le tour)"),
        Line::from(""),
        titre("Partie"),
        touche("n", "nouvelle partie, mêmes réglages (fin de partie)"),
        touche("m", "retour au menu (fin de partie)"),
        touche("q", "quitter"),
        Line::from(""),
        titre("Légende"),
        legende(
            Marques {
                selection: true,
                ..Marques::default()
            },
            "tuile sélectionnée",
        ),
        legende(
            Marques {
                posee: true,
                ..Marques::default()
            },
            "posée depuis votre main pendant ce tour",
        ),
        legende(
            Marques {
                attenuee: true,
                ..Marques::default()
            },
            "combinaison verrouillée avant votre pose initiale",
        ),
        Line::from(vec![
            Span::styled("  ✓ 30", Style::new().green()),
            Span::raw(" / "),
            Span::styled("✗", Style::new().red().bold()),
            Span::raw("  combinaison modifiée valide (points) / invalide"),
        ]),
        Line::from(""),
        Line::from("une touche pour fermer")
            .style(Style::new().dark_gray())
            .centered(),
    ]);

    let zone_ecran = frame.area();
    // Terminal trop bas : les lignes vides sautent pour tout garder visible
    if lignes.len() as u16 + 2 > zone_ecran.height {
        lignes.retain(|ligne| ligne.width() > 0);
    }
    let hauteur = (lignes.len() as u16 + 2).min(zone_ecran.height);
    let largeur = 66.min(zone_ecran.width);
    let [zone] = Layout::vertical([Constraint::Length(hauteur)])
        .flex(Flex::Center)
        .areas(zone_ecran);
    let [zone] = Layout::horizontal([Constraint::Length(largeur)])
        .flex(Flex::Center)
        .areas(zone);
    frame.render_widget(Clear, zone);
    frame.render_widget(
        Paragraph::new(lignes).block(Block::bordered().title(" Aide ")),
        zone,
    );
}

/// Une suggestion sur une ligne : « Poser » et les combinaisons avec leurs
/// points, ou « Compléter » et les combinaisons modifiées du plateau (les
/// tuiles venues de la main soulignées)
fn ligne_suggestion(app: &App, suggestions: &Suggestions, coup: &Coup) -> Line<'static> {
    let (verbe, combinaisons): (&str, Vec<&Combinaison>) = match coup {
        Coup::Poser(combinaisons) => ("Poser     ", combinaisons.iter().collect()),
        Coup::Manipuler(plateau) => (
            "Compléter ",
            plateau
                .iter()
                .filter(|combinaison| !suggestions.plateau_base.contains(combinaison))
                .collect(),
        ),
        Coup::Terminer | Coup::Piocher => ("", Vec::new()),
    };
    let mut spans = vec![Span::raw(verbe)];
    for (i, combinaison) in combinaisons.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled("  │  ", Style::new().dark_gray()));
        }
        let mut rangee = (*combinaison).clone();
        ranger(&mut rangee);
        spans.extend(espacer(rangee.Tuiles.iter().map(|tuile| {
            span_tuile_marquee(
                tuile,
                Marques {
                    posee: matches!(coup, Coup::Manipuler(_))
                        && app.brouillon.vient_de_la_main(tuile.id),
                    ..Marques::default()
                },
            )
        })));
    }
    if let Coup::Poser(combinaisons) = coup {
        let points: u32 = combinaisons.iter().map(|c| c.points()).sum();
        spans.push(Span::styled(
            format!("   {points} pts"),
            Style::new().green(),
        ));
    }
    Line::from(spans)
}

/// Le panneau des suggestions, centré ; la suggestion choisie en vidéo
/// inverse, la liste défile pour qu'elle reste visible
fn dessiner_suggestions(frame: &mut Frame, app: &App, suggestions: &Suggestions) {
    let zone_ecran = frame.area();
    let largeur = zone_ecran.width.saturating_sub(4).min(90);
    let hauteur = (suggestions.coups.len() as u16 + 4).min(zone_ecran.height.saturating_sub(2));
    let [zone] = Layout::vertical([Constraint::Length(hauteur)])
        .flex(Flex::Center)
        .areas(zone_ecran);
    let [zone] = Layout::horizontal([Constraint::Length(largeur)])
        .flex(Flex::Center)
        .areas(zone);

    let visibles = hauteur.saturating_sub(4) as usize;
    let debut = (suggestions.index + 1).saturating_sub(visibles);
    let mut lignes: Vec<Line> = suggestions
        .coups
        .iter()
        .enumerate()
        .skip(debut)
        .take(visibles)
        .map(|(i, coup)| {
            let ligne = ligne_suggestion(app, suggestions, coup);
            if i == suggestions.index {
                ligne.patch_style(Style::new().add_modifier(Modifier::REVERSED))
            } else {
                ligne
            }
        })
        .collect();
    lignes.push(Line::from(""));
    lignes.push(
        Line::from("↑↓ choisir · entrée appliquer au brouillon · échap fermer")
            .style(Style::new().dark_gray()),
    );

    let nombre = suggestions.coups.len();
    let titre = if suggestions.depuis_brouillon {
        format!(" Suggestions ({nombre}) — s'ajoutent à votre brouillon ")
    } else if app.brouillon.est_modifie() {
        format!(" Suggestions ({nombre}) — brouillon invalide : elles le remplacent ")
    } else {
        format!(" Suggestions ({nombre}) ")
    };
    frame.render_widget(Clear, zone);
    frame.render_widget(
        Paragraph::new(lignes).block(Block::bordered().title(titre)),
        zone,
    );
}

/// Deux lignes en bas : l'état (erreur, message, à qui de jouer), puis les
/// touches utiles
fn lignes_etat(app: &App) -> Vec<Line<'static>> {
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
        "n nouvelle partie · m menu · q quitter".to_string()
    } else {
        format!(
            "h aide · espace choisir · entrée déposer · v valider · p piocher · \
             échap annuler{} · q quitter",
            if app.suggestions_actives {
                " · ? suggestions"
            } else {
                ""
            }
        )
    };
    vec![
        Line::from(Span::styled(format!(" {etat}"), style)),
        Line::from(Span::styled(
            format!(" {touches}"),
            Style::new().dark_gray(),
        )),
    ]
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
        Line::from("n nouvelle partie · m menu · q quitter")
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

/// Le plateau du brouillon : une combinaison par ligne, numérotée. Les
/// combinaisons nouvelles ou remaniées affichent leur validité ; pendant le
/// tour de l'humain, une dernière ligne sert à créer une combinaison.
fn dessiner_plateau(frame: &mut Frame, zone: Rect, app: &App) {
    let brouillon = &app.brouillon;
    let edition = app.tour_humain();
    let curseur = (edition && app.curseur.zone == Zone::Plateau).then_some(app.curseur);

    let mut lignes: Vec<Line> = brouillon
        .combinaisons
        .iter()
        .enumerate()
        .map(|(i, combinaison)| {
            let verrouillee = brouillon.est_verrouillee(i);
            let mut spans = vec![Span::styled(
                format!("{:>2} │ ", i + 1),
                Style::new().dark_gray(),
            )];
            spans.extend(espacer(combinaison.Tuiles.iter().enumerate().map(
                |(j, tuile)| {
                    span_tuile_marquee(
                        tuile,
                        Marques {
                            curseur: curseur.is_some_and(|c| c.ligne == i && c.colonne == j),
                            selection: brouillon.est_selectionnee(tuile.id),
                            posee: brouillon.vient_de_la_main(tuile.id),
                            attenuee: verrouillee,
                        },
                    )
                },
            )));
            if brouillon.est_modifiee(i) {
                spans.push(marque_validite(combinaison));
            }
            Line::from(spans)
        })
        .collect();

    if edition {
        let style = if curseur.is_some_and(|c| c.ligne >= brouillon.combinaisons.len()) {
            Style::new().reversed()
        } else {
            Style::new().dark_gray()
        };
        lignes.push(Line::from(vec![
            Span::raw("   "),
            Span::styled(" + nouvelle combinaison ", style),
        ]));
    } else if lignes.is_empty() {
        lignes.push(Line::from("Le plateau est vide.").style(Style::new().dark_gray().italic()));
    }

    // Défilement : la ligne du curseur reste visible
    let visibles = zone.height.saturating_sub(2) as usize;
    let ligne_curseur = curseur.map_or(0, |c| c.ligne);
    let debut = (ligne_curseur + 1).saturating_sub(visibles);

    frame.render_widget(
        Paragraph::new(lignes)
            .scroll((debut as u16, 0))
            .block(Block::bordered().title(titre_plateau(brouillon, edition))),
        zone,
    );
}

/// « ✓ 21 » en vert pour une combinaison valide, « ✗ » en rouge sinon
fn marque_validite(combinaison: &Combinaison) -> Span<'static> {
    if combinaison.est_valide() {
        Span::styled(
            format!("  ✓ {}", combinaison.points()),
            Style::new().green(),
        )
    } else {
        Span::styled("  ✗".to_string(), Style::new().red().bold())
    }
}

/// Titre du plateau ; avant la pose initiale, le compteur des 30 points
fn titre_plateau(brouillon: &Brouillon, edition: bool) -> Line<'static> {
    if !edition || brouillon.a_fait_pose_initiale {
        return Line::from(" Plateau ");
    }
    let points = brouillon.points_nouvelles();
    let style = if points >= POINTS_POSE_INITIALE {
        Style::new().green().bold()
    } else {
        Style::new().yellow()
    };
    Line::from(vec![
        Span::raw(" Plateau — "),
        Span::styled(
            format!("pose initiale : {points} / {POINTS_POSE_INITIALE} pts"),
            style,
        ),
        Span::raw(" "),
    ])
}

/// Des spans de tuiles répartis en lignes d'au plus `largeur` colonnes,
/// sans jamais couper une tuile (« [ 8] » fait 4 colonnes, plus un espace
/// entre deux). Toujours au moins une ligne, même vide.
pub fn lignes_de_tuiles(spans: Vec<Span<'static>>, largeur: u16) -> Vec<Line<'static>> {
    let par_ligne = ((largeur as usize + 1) / 5).max(1);
    let mut lignes: Vec<Line> = spans
        .chunks(par_ligne)
        .map(|morceau| Line::from(espacer(morceau.iter().cloned())))
        .collect();
    if lignes.is_empty() {
        lignes.push(Line::default());
    }
    lignes
}

/// L'écran de configuration : un formulaire centré, une ligne par champ,
/// le champ courant en vidéo inverse. Les valeurs à choisir s'affichent
/// « ◀ valeur ▶ », les champs texte avec un curseur quand ils sont actifs.
pub fn dessiner_config(frame: &mut Frame, ecran: &EcranConfig) {
    let config = &ecran.config;
    let champ_courant = ecran.champ_courant();
    let mut lignes = vec![Line::from("")];
    for champ in ecran.champs() {
        let actif = champ == champ_courant;
        let (libelle, valeur) = match champ {
            Champ::NomHumain => ("Votre nom".to_string(), texte(&config.nom_humain, actif)),
            Champ::NombreAdversaires => (
                "Adversaires".to_string(),
                choix(config.adversaires.len().to_string(), actif),
            ),
            Champ::Place => (
                "Votre place".to_string(),
                choix(config.place.libelle(), actif),
            ),
            Champ::Type(i) => (
                format!("Adversaire {}", i + 1),
                choix(
                    config.adversaires[i].type_adversaire.libelle().to_string(),
                    actif,
                ),
            ),
            Champ::Simulations(i) => (
                "  Simulations".to_string(),
                choix(config.adversaires[i].simulations.to_string(), actif),
            ),
            Champ::NomAdversaire(i) => (
                "  Nom".to_string(),
                texte(&config.adversaires[i].nom, actif),
            ),
            Champ::Graine => {
                let valeur = if config.graine.is_empty() && !actif {
                    "  aléatoire".to_string()
                } else {
                    texte(&config.graine, actif)
                };
                ("Graine".to_string(), valeur)
            }
            Champ::Suggestions => (
                "Suggestions (?)".to_string(),
                choix(
                    if config.suggestions { "oui" } else { "non" }.to_string(),
                    actif,
                ),
            ),
            Champ::Lancer => {
                lignes.push(Line::from(""));
                let style = if actif {
                    Style::new().reversed().bold()
                } else {
                    Style::new().bold()
                };
                lignes.push(Line::from(Span::styled("[ Lancer la partie ]", style)).centered());
                continue;
            }
        };
        let style = if actif {
            Style::new().reversed()
        } else {
            Style::new()
        };
        // Une ligne vide sépare les adversaires
        if matches!(champ, Champ::Type(_) | Champ::Graine) {
            lignes.push(Line::from(""));
        }
        let couleur_valeur = match champ {
            Champ::Type(i) if config.adversaires[i].type_adversaire == TypeAdversaire::Ismcts => {
                Style::new().magenta()
            }
            _ => Style::new().cyan(),
        };
        lignes.push(Line::from(vec![
            Span::styled(format!("  {libelle:<18}"), style),
            Span::styled(format!(" {valeur:<20}"), style.patch(couleur_valeur)),
        ]));
    }
    lignes.push(Line::from(""));
    if let Some(erreur) = &ecran.erreur {
        lignes.push(Line::from(Span::styled(erreur.clone(), Style::new().red().bold())).centered());
    }
    lignes.push(
        Line::from("↑↓ choisir · ←→ changer · tapez pour écrire · entrée valider · échap quitter")
            .style(Style::new().dark_gray())
            .centered(),
    );

    let zone_ecran = frame.area();
    let hauteur = (lignes.len() as u16 + 2).min(zone_ecran.height);
    let largeur = 84.min(zone_ecran.width);
    let [zone] = Layout::vertical([Constraint::Length(hauteur)])
        .flex(Flex::Center)
        .areas(zone_ecran);
    let [zone] = Layout::horizontal([Constraint::Length(largeur)])
        .flex(Flex::Center)
        .areas(zone);
    frame.render_widget(
        Paragraph::new(lignes).block(Block::bordered().title(" Rummikub — nouvelle partie ")),
        zone,
    );
}

/// « ◀ valeur ▶ » pour le champ actif, la valeur seule sinon
fn choix(valeur: String, actif: bool) -> String {
    if actif {
        format!("◀ {valeur} ▶")
    } else {
        format!("  {valeur}")
    }
}

/// La valeur d'un champ texte, suivie d'un curseur quand il est actif
fn texte(valeur: &str, actif: bool) -> String {
    if actif {
        format!("  {valeur}▏")
    } else {
        format!("  {valeur}")
    }
}

#[cfg(test)]
mod tests;
