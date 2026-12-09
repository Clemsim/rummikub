//! Correspondance touche -> action. Le reste de l'appli ne voit jamais de
//! touche brute, seulement des `Action`.

use crate::app::{Action, Direction};
use crate::config::ActionConfig;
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
        KeyCode::Char('m') => Some(Action::Menu),
        KeyCode::Left => Some(Action::Deplacer(Direction::Gauche)),
        KeyCode::Right => Some(Action::Deplacer(Direction::Droite)),
        KeyCode::Up => Some(Action::Deplacer(Direction::Haut)),
        KeyCode::Down => Some(Action::Deplacer(Direction::Bas)),
        KeyCode::Tab | KeyCode::BackTab => Some(Action::ChangerZone),
        KeyCode::Char(' ') => Some(Action::Selectionner),
        KeyCode::Enter => Some(Action::Deposer),
        KeyCode::Char('x') => Some(Action::Couper),
        KeyCode::Char('v') => Some(Action::Valider),
        KeyCode::Esc => Some(Action::Annuler),
        KeyCode::Char('s') => Some(Action::Trier),
        KeyCode::Char('?') => Some(Action::Suggestions),
        KeyCode::Char('h') | KeyCode::F(1) => Some(Action::Aide),
        KeyCode::Char('c') if touche.modifiers.contains(KeyModifiers::CONTROL) => {
            Some(Action::Quitter)
        }
        _ => None,
    }
}

/// Les touches de l'écran de configuration : les caractères vont aux
/// champs texte, Échap ou Ctrl+C quittent
pub fn action_config_depuis_touche(touche: KeyEvent) -> Option<ActionConfig> {
    if touche.kind != KeyEventKind::Press {
        return None;
    }
    match touche.code {
        KeyCode::Char('c') if touche.modifiers.contains(KeyModifiers::CONTROL) => {
            Some(ActionConfig::Quitter)
        }
        KeyCode::Esc => Some(ActionConfig::Quitter),
        KeyCode::Up | KeyCode::BackTab => Some(ActionConfig::Haut),
        KeyCode::Down | KeyCode::Tab => Some(ActionConfig::Bas),
        KeyCode::Left => Some(ActionConfig::Gauche),
        KeyCode::Right => Some(ActionConfig::Droite),
        KeyCode::Enter => Some(ActionConfig::Valider),
        KeyCode::Backspace => Some(ActionConfig::Effacer),
        KeyCode::Char(caractere) => Some(ActionConfig::Caractere(caractere)),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
