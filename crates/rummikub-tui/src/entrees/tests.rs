use super::*;
use ratatui::crossterm::event::KeyEventState;

fn appui(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

#[test]
fn q_and_ctrl_c_quit() {
    assert_eq!(
        action_depuis_touche(appui(KeyCode::Char('q'), KeyModifiers::NONE)),
        Some(Action::Quitter)
    );
    assert_eq!(
        action_depuis_touche(appui(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Some(Action::Quitter)
    );
}

#[test]
fn p_draws_and_n_restarts() {
    assert_eq!(
        action_depuis_touche(appui(KeyCode::Char('p'), KeyModifiers::NONE)),
        Some(Action::Piocher)
    );
    assert_eq!(
        action_depuis_touche(appui(KeyCode::Char('n'), KeyModifiers::NONE)),
        Some(Action::NouvellePartie)
    );
}

#[test]
fn plain_c_and_unknown_keys_do_nothing() {
    assert_eq!(
        action_depuis_touche(appui(KeyCode::Char('c'), KeyModifiers::NONE)),
        None
    );
    assert_eq!(
        action_depuis_touche(appui(KeyCode::F(5), KeyModifiers::NONE)),
        None
    );
}

#[test]
fn key_release_is_ignored() {
    let relache = KeyEvent {
        code: KeyCode::Char('q'),
        modifiers: KeyModifiers::NONE,
        kind: KeyEventKind::Release,
        state: KeyEventState::NONE,
    };
    assert_eq!(action_depuis_touche(relache), None);
}
