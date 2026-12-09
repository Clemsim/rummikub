//! Correspondance touche -> action. Le reste de l'appli ne voit jamais de
//! touche brute, seulement des `Action`.

use crate::app::Action;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// L'action associée à une touche, s'il y en a une. Seuls les appuis
/// comptent (certains terminaux émettent aussi les relâchements).
pub fn action_depuis_touche(touche: KeyEvent) -> Option<Action> {
    if touche.kind != KeyEventKind::Press {
        return None;
    }
    match touche.code {
        KeyCode::Char('q') => Some(Action::Quitter),
        KeyCode::Char('p') => Some(Action::Piocher),
        KeyCode::Char('n') => Some(Action::NouvellePartie),
        KeyCode::Char('c') if touche.modifiers.contains(KeyModifiers::CONTROL) => {
            Some(Action::Quitter)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
