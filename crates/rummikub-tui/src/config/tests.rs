use super::*;

/// Écran avec le curseur placé sur un champ donné
fn ecran_sur(config: Config, champ: Champ) -> EcranConfig {
    let mut ecran = EcranConfig::nouveau(config);
    ecran.index = ecran.champs().iter().position(|c| *c == champ).unwrap();
    ecran
}

#[test]
fn default_config_is_one_heuristic_bot_without_suggestions() {
    let config = Config::default();
    assert_eq!(config.place_effective(), Ok(0));
    assert_eq!(config.noms(0), vec!["Vous", "Bot 1"]);
    assert_eq!(
        config.sieges(0),
        vec![Siege::Humain, Siege::Ia(Adversaire::Heuristique)]
    );
    assert_eq!(config.graine(), Ok(None));
    assert!(!config.suggestions);
}

#[test]
fn cursor_starts_on_launch_and_enter_launches() {
    let mut ecran = EcranConfig::nouveau(Config::default());
    assert_eq!(ecran.champ_courant(), Champ::Lancer);
    assert_eq!(
        ecran.appliquer(ActionConfig::Valider),
        Some(Sortie::Lancer(Config::default()))
    );
}

#[test]
fn opponent_count_stays_between_one_and_three() {
    let mut ecran = ecran_sur(Config::default(), Champ::NombreAdversaires);
    for _ in 0..5 {
        ecran.appliquer(ActionConfig::Droite);
    }
    assert_eq!(ecran.config.adversaires.len(), 3);
    assert_eq!(
        ecran.config.noms(0),
        vec!["Vous", "Bot 1", "Bot 2", "Bot 3"]
    );
    for _ in 0..5 {
        ecran.appliquer(ActionConfig::Gauche);
    }
    assert_eq!(ecran.config.adversaires.len(), 1);
}

#[test]
fn ismcts_shows_a_simulations_field_with_preset_steps() {
    let mut ecran = ecran_sur(Config::default(), Champ::Type(0));
    assert!(!ecran.champs().contains(&Champ::Simulations(0)));
    ecran.appliquer(ActionConfig::Droite);
    assert_eq!(
        ecran.config.adversaires[0].type_adversaire,
        TypeAdversaire::Ismcts
    );
    assert!(ecran.champs().contains(&Champ::Simulations(0)));

    ecran.appliquer(ActionConfig::Bas);
    assert_eq!(ecran.champ_courant(), Champ::Simulations(0));
    ecran.appliquer(ActionConfig::Droite);
    assert_eq!(ecran.config.adversaires[0].simulations, 500);
    for _ in 0..10 {
        ecran.appliquer(ActionConfig::Gauche);
    }
    assert_eq!(ecran.config.adversaires[0].simulations, 50);
    assert_eq!(
        ecran.config.sieges(0)[1],
        Siege::Ia(Adversaire::Ismcts { simulations: 50 })
    );
}

#[test]
fn typing_edits_names_and_empty_name_falls_back() {
    let mut ecran = ecran_sur(Config::default(), Champ::NomHumain);
    for _ in 0..4 {
        ecran.appliquer(ActionConfig::Effacer);
    }
    assert_eq!(
        ecran.config.noms(0)[0],
        "Vous",
        "nom vide : valeur par défaut"
    );
    for c in "Clem".chars() {
        ecran.appliquer(ActionConfig::Caractere(c));
    }
    assert_eq!(ecran.config.noms(0)[0], "Clem");
    // Les touches de valeur n'ont pas d'effet sur un champ texte
    ecran.appliquer(ActionConfig::Droite);
    assert_eq!(ecran.config.nom_humain, "Clem");
}

#[test]
fn seed_accepts_digits_only() {
    let mut ecran = ecran_sur(Config::default(), Champ::Graine);
    for c in "4a2".chars() {
        ecran.appliquer(ActionConfig::Caractere(c));
    }
    assert_eq!(ecran.config.graine, "42");
    assert_eq!(ecran.config.graine(), Ok(Some(42)));
}

#[test]
fn seed_overflow_is_reported_on_launch() {
    let config = Config {
        graine: "99999999999999999999".to_string(),
        ..Config::default()
    };
    let mut ecran = EcranConfig::nouveau(config);
    assert_eq!(ecran.appliquer(ActionConfig::Valider), None);
    assert!(
        ecran
            .erreur
            .as_deref()
            .unwrap()
            .starts_with("Graine invalide")
    );
}

#[test]
fn enter_moves_down_and_escape_quits() {
    let mut ecran = ecran_sur(Config::default(), Champ::NomHumain);
    assert_eq!(ecran.appliquer(ActionConfig::Valider), None);
    assert_eq!(ecran.champ_courant(), Champ::NombreAdversaires);
    assert_eq!(
        ecran.appliquer(ActionConfig::Quitter),
        Some(Sortie::Quitter)
    );
}

#[test]
fn suggestions_toggle() {
    let mut ecran = ecran_sur(Config::default(), Champ::Suggestions);
    ecran.appliquer(ActionConfig::Droite);
    assert!(ecran.config.suggestions);
    ecran.appliquer(ActionConfig::Gauche);
    assert!(!ecran.config.suggestions);
}

#[test]
fn human_place_cycles_and_is_inserted_in_play_order() {
    let mut ecran = ecran_sur(Config::default(), Champ::NombreAdversaires);
    ecran.appliquer(ActionConfig::Droite); // 2 adversaires, 3 joueurs
    ecran.appliquer(ActionConfig::Bas);
    assert_eq!(ecran.champ_courant(), Champ::Place);
    let mut vues = Vec::new();
    for _ in 0..4 {
        ecran.appliquer(ActionConfig::Droite);
        vues.push(ecran.config.place);
    }
    assert_eq!(
        vues,
        vec![
            Place::Numero(1),
            Place::Numero(2),
            Place::Aleatoire,
            Place::Numero(0)
        ]
    );
    ecran.appliquer(ActionConfig::Gauche);
    assert_eq!(ecran.config.place, Place::Aleatoire);

    ecran.config.place = Place::Numero(1);
    assert_eq!(ecran.config.noms(1), vec!["Bot 1", "Vous", "Bot 2"]);
    assert_eq!(ecran.config.sieges(1)[1], Siege::Humain);
}

#[test]
fn fewer_opponents_clamp_a_fixed_place() {
    let mut config = Config::default();
    config.adversaires.push(ConfigAdversaire::par_defaut(2));
    config.place = Place::Numero(2);
    let mut ecran = ecran_sur(config, Champ::NombreAdversaires);
    ecran.appliquer(ActionConfig::Gauche);
    assert_eq!(ecran.config.place, Place::Numero(1));
}

#[test]
fn random_place_follows_the_seed() {
    let mut config = Config::default();
    config.adversaires.push(ConfigAdversaire::par_defaut(2));
    config.adversaires.push(ConfigAdversaire::par_defaut(3));
    config.place = Place::Aleatoire;
    let places: Vec<usize> = (0..40)
        .map(|graine| {
            config.graine = graine.to_string();
            config.place_effective().unwrap()
        })
        .collect();
    // Même graine, même place
    config.graine = "7".to_string();
    assert_eq!(config.place_effective().unwrap(), places[7]);
    // Toutes les places sont atteintes sur 40 graines
    for place in 0..4 {
        assert!(
            places.contains(&place),
            "place {place} jamais tirée : {places:?}"
        );
    }
}
