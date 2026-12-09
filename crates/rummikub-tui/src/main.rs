// Point d'entrée du TUI : l'écran de configuration, puis la partie ; on
// revient au menu depuis l'écran de fin. Boucle dessin -> événement -> action.
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event};
use rummikub_tui::app::App;
use rummikub_tui::config::{Config, EcranConfig, Sortie};
use rummikub_tui::entrees::{action_config_depuis_touche, action_depuis_touche};
use rummikub_tui::rendu::{dessiner, dessiner_config};
use std::io;
use std::time::Duration;

/// Attente maximale d'une touche avant de relever le calcul des IA
const INTERVALLE: Duration = Duration::from_millis(50);

/// L'écran affiché
enum Ecran {
    Config(EcranConfig),
    /// La partie, et les réglages qui l'ont lancée (repris au retour au menu)
    Jeu(Box<App>, Config),
}

fn main() -> io::Result<()> {
    // ratatui::run restaure le terminal à la sortie, y compris sur panique
    ratatui::run(boucle)
}

fn boucle(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let mut ecran = Ecran::Config(EcranConfig::nouveau(Config::default()));
    loop {
        ecran = match ecran {
            Ecran::Config(mut config) => {
                terminal.draw(|frame| dessiner_config(frame, &config))?;
                let sortie = match event::read()? {
                    Event::Key(touche) => action_config_depuis_touche(touche)
                        .and_then(|action| config.appliquer(action)),
                    _ => None,
                };
                match sortie {
                    Some(Sortie::Quitter) => return Ok(()),
                    Some(Sortie::Lancer(reglages)) => match App::depuis_config(&reglages) {
                        Ok(app) => Ecran::Jeu(Box::new(app), reglages),
                        Err(erreur) => {
                            config.erreur = Some(erreur);
                            Ecran::Config(config)
                        }
                    },
                    None => Ecran::Config(config),
                }
            }
            Ecran::Jeu(mut app, reglages) => {
                app.avancer();
                terminal.draw(|frame| dessiner(frame, &app))?;
                if event::poll(INTERVALLE)?
                    && let Event::Key(touche) = event::read()?
                    && let Some(action) = action_depuis_touche(touche)
                {
                    app.appliquer(action);
                }
                if app.quitter {
                    return Ok(());
                }
                if app.retour_menu {
                    Ecran::Config(EcranConfig::nouveau(reglages))
                } else {
                    Ecran::Jeu(app, reglages)
                }
            }
        };
    }
}
