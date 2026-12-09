// Point d'entrée du TUI : initialise le terminal, puis boucle
// dessin -> événement -> action jusqu'à ce que l'utilisateur quitte.
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event};
use rummikub_tui::{app::App, entrees::action_depuis_touche, rendu::dessiner};
use std::io;
use std::time::Duration;

/// Attente maximale d'une touche avant de relever le calcul des IA
const INTERVALLE: Duration = Duration::from_millis(50);

fn main() -> io::Result<()> {
    // ratatui::run restaure le terminal à la sortie, y compris sur panique
    ratatui::run(boucle)
}

fn boucle(terminal: &mut DefaultTerminal) -> io::Result<()> {
    // Option provisoire en ligne de commande, en attendant l'écran de
    // configuration : --suggestions active l'aide (?)
    let suggestions = std::env::args().any(|argument| argument == "--suggestions");
    let mut app = App::nouvelle().avec_suggestions(suggestions);
    while !app.quitter {
        app.avancer();
        terminal.draw(|frame| dessiner(frame, &app))?;
        if event::poll(INTERVALLE)?
            && let Event::Key(touche) = event::read()?
            && let Some(action) = action_depuis_touche(touche)
        {
            app.appliquer(action);
        }
    }
    Ok(())
}
