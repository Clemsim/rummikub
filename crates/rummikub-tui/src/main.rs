// Point d'entrée du TUI : initialise le terminal, puis boucle
// dessin -> événement -> action jusqu'à ce que l'utilisateur quitte.
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event};
use rummikub_tui::{app::App, entrees::action_depuis_touche, rendu::dessiner};
use std::io;

fn main() -> io::Result<()> {
    // ratatui::run restaure le terminal à la sortie, y compris sur panique
    ratatui::run(boucle)
}

fn boucle(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let mut app = App::nouvelle();
    while !app.quitter {
        terminal.draw(|frame| dessiner(frame, &app))?;
        if let Event::Key(touche) = event::read()?
            && let Some(action) = action_depuis_touche(touche)
        {
            app.appliquer(action);
        }
    }
    Ok(())
}
