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
fn editing_keys_map_to_draft_actions() {
    let cas = [
        (KeyCode::Left, Action::Deplacer(Direction::Gauche)),
        (KeyCode::Right, Action::Deplacer(Direction::Droite)),
        (KeyCode::Up, Action::Deplacer(Direction::Haut)),
        (KeyCode::Down, Action::Deplacer(Direction::Bas)),
        (KeyCode::Tab, Action::ChangerZone),
        (KeyCode::Char(' '), Action::Selectionner),
        (KeyCode::Enter, Action::Deposer),
        (KeyCode::Char('x'), Action::Couper),
        (KeyCode::Char('v'), Action::Valider),
        (KeyCode::Esc, Action::Annuler),
        (KeyCode::Char('s'), Action::Trier),
        (KeyCode::Char('?'), Action::Suggestions),
        (KeyCode::Char('h'), Action::Aide),
        (KeyCode::F(1), Action::Aide),
    ];
    for (code, action) in cas {
        assert_eq!(
            action_depuis_touche(appui(code, KeyModifiers::NONE)),
            Some(action),
            "{code:?}"
        );
    }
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

#[test]
fn m_returns_to_menu() {
    assert_eq!(
        action_depuis_touche(appui(KeyCode::Char('m'), KeyModifiers::NONE)),
        Some(Action::Menu)
    );
}

#[test]
fn config_keys_send_letters_to_text_fields() {
    let config = |code| action_config_depuis_touche(appui(code, KeyModifiers::NONE));
    // 'q' s'écrit dans un nom : il ne quitte pas l'écran de configuration
    assert_eq!(
        config(KeyCode::Char('q')),
        Some(ActionConfig::Caractere('q'))
    );
    assert_eq!(config(KeyCode::Esc), Some(ActionConfig::Quitter));
    assert_eq!(config(KeyCode::Tab), Some(ActionConfig::Bas));
    assert_eq!(config(KeyCode::Backspace), Some(ActionConfig::Effacer));
    assert_eq!(config(KeyCode::Enter), Some(ActionConfig::Valider));
    assert_eq!(
        action_config_depuis_touche(appui(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Some(ActionConfig::Quitter)
    );
}
