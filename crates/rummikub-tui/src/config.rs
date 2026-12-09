//! L'écran de configuration affiché au lancement : nom de l'humain,
//! adversaires (type, force, nom), graine, option des suggestions. Logique
//! pure (état du formulaire et transitions), testable sans terminal ; le
//! rendu vit dans `rendu`, la correspondance des touches dans `entrees`.

use crate::adversaires::Adversaire;
use crate::app::Siege;

/// Les forces proposées pour ISMCTS, en nombre de simulations par décision
pub const SIMULATIONS: [usize; 8] = [50, 100, 200, 300, 500, 1000, 2000, 5000];

/// Longueur maximale d'un nom ou de la graine saisie
const LONGUEUR_MAX: usize = 20;

/// Nombre d'adversaires : le Rummikub se joue de 2 à 4 joueurs
const ADVERSAIRES: std::ops::RangeInclusive<usize> = 1..=3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeAdversaire {
    Heuristique,
    Ismcts,
}

impl TypeAdversaire {
    pub fn libelle(self) -> &'static str {
        match self {
            TypeAdversaire::Heuristique => "Heuristique",
            TypeAdversaire::Ismcts => "ISMCTS",
        }
    }

    fn suivant(self) -> Self {
        match self {
            TypeAdversaire::Heuristique => TypeAdversaire::Ismcts,
            TypeAdversaire::Ismcts => TypeAdversaire::Heuristique,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigAdversaire {
    pub type_adversaire: TypeAdversaire,
    /// Utilisé seulement par ISMCTS ; conservé si l'on change de type
    pub simulations: usize,
    pub nom: String,
}

impl ConfigAdversaire {
    fn par_defaut(numero: usize) -> Self {
        Self {
            type_adversaire: TypeAdversaire::Heuristique,
            simulations: 300,
            nom: format!("Bot {numero}"),
        }
    }

    pub fn adversaire(&self) -> Adversaire {
        match self.type_adversaire {
            TypeAdversaire::Heuristique => Adversaire::Heuristique,
            TypeAdversaire::Ismcts => Adversaire::Ismcts {
                simulations: self.simulations,
            },
        }
    }
}

/// Les réglages d'une partie
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub nom_humain: String,
    /// De 1 à 3 adversaires, dans l'ordre de jeu après l'humain
    pub adversaires: Vec<ConfigAdversaire>,
    /// Graine telle que saisie : vide = distribution aléatoire
    pub graine: String,
    /// Option des suggestions (?), désactivée par défaut : c'est une aide
    pub suggestions: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            nom_humain: "Vous".to_string(),
            adversaires: vec![ConfigAdversaire::par_defaut(1)],
            graine: String::new(),
            suggestions: false,
        }
    }
}

impl Config {
    /// La graine saisie : None si vide (distribution aléatoire)
    pub fn graine(&self) -> Result<Option<u64>, String> {
        let graine = self.graine.trim();
        if graine.is_empty() {
            return Ok(None);
        }
        graine
            .parse()
            .map(Some)
            .map_err(|_| format!("Graine invalide : « {graine} » (un entier positif, ou vide)."))
    }

    /// Les noms dans l'ordre de jeu, l'humain en premier ; un nom laissé
    /// vide reprend sa valeur par défaut
    pub fn noms(&self) -> Vec<String> {
        let nom_ou = |nom: &str, defaut: String| {
            let nom = nom.trim();
            if nom.is_empty() {
                defaut
            } else {
                nom.to_string()
            }
        };
        std::iter::once(nom_ou(&self.nom_humain, "Vous".to_string()))
            .chain(
                self.adversaires
                    .iter()
                    .enumerate()
                    .map(|(i, adversaire)| nom_ou(&adversaire.nom, format!("Bot {}", i + 1))),
            )
            .collect()
    }

    /// Un siège par joueur, l'humain en premier
    pub fn sieges(&self) -> Vec<Siege> {
        std::iter::once(Siege::Humain)
            .chain(
                self.adversaires
                    .iter()
                    .map(|adversaire| Siege::Ia(adversaire.adversaire())),
            )
            .collect()
    }
}

/// Une ligne du formulaire
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Champ {
    NomHumain,
    NombreAdversaires,
    Type(usize),
    /// Seulement pour un adversaire ISMCTS
    Simulations(usize),
    NomAdversaire(usize),
    Graine,
    Suggestions,
    Lancer,
}

/// Ce que l'utilisateur fait sur l'écran de configuration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionConfig {
    Haut,
    Bas,
    Gauche,
    Droite,
    /// Un caractère tapé : écrit dans un champ texte
    Caractere(char),
    Effacer,
    /// Entrée : lance la partie sur « Lancer », passe au champ suivant sinon
    Valider,
    Quitter,
}

/// Ce qui fait quitter l'écran de configuration
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sortie {
    Lancer(Config),
    Quitter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EcranConfig {
    pub config: Config,
    /// Index du champ courant dans `champs()`
    pub index: usize,
    /// Erreur de validation à afficher (graine invalide…)
    pub erreur: Option<String>,
}

impl EcranConfig {
    pub fn nouveau(config: Config) -> Self {
        // Le curseur démarre sur « Lancer » : relancer avec les mêmes
        // réglages ne demande qu'Entrée
        let mut ecran = Self {
            config,
            index: 0,
            erreur: None,
        };
        ecran.index = ecran.champs().len() - 1;
        ecran
    }

    /// Les champs visibles, dans l'ordre d'affichage
    pub fn champs(&self) -> Vec<Champ> {
        let mut champs = vec![Champ::NomHumain, Champ::NombreAdversaires];
        for (i, adversaire) in self.config.adversaires.iter().enumerate() {
            champs.push(Champ::Type(i));
            if adversaire.type_adversaire == TypeAdversaire::Ismcts {
                champs.push(Champ::Simulations(i));
            }
            champs.push(Champ::NomAdversaire(i));
        }
        champs.extend([Champ::Graine, Champ::Suggestions, Champ::Lancer]);
        champs
    }

    pub fn champ_courant(&self) -> Champ {
        self.champs()[self.index]
    }

    /// Le texte modifiable du champ courant, s'il s'agit d'un champ texte
    fn texte_courant(&mut self) -> Option<&mut String> {
        match self.champ_courant() {
            Champ::NomHumain => Some(&mut self.config.nom_humain),
            Champ::NomAdversaire(i) => Some(&mut self.config.adversaires[i].nom),
            Champ::Graine => Some(&mut self.config.graine),
            _ => None,
        }
    }

    pub fn appliquer(&mut self, action: ActionConfig) -> Option<Sortie> {
        self.erreur = None;
        match action {
            ActionConfig::Haut => self.index = self.index.saturating_sub(1),
            ActionConfig::Bas => self.index = (self.index + 1).min(self.champs().len() - 1),
            ActionConfig::Gauche => self.changer(false),
            ActionConfig::Droite => self.changer(true),
            ActionConfig::Caractere(caractere) => {
                let graine = self.champ_courant() == Champ::Graine;
                if let Some(texte) = self.texte_courant()
                    && texte.chars().count() < LONGUEUR_MAX
                    && (!graine || caractere.is_ascii_digit())
                {
                    texte.push(caractere);
                }
            }
            ActionConfig::Effacer => {
                if let Some(texte) = self.texte_courant() {
                    texte.pop();
                }
            }
            ActionConfig::Valider => {
                if self.champ_courant() != Champ::Lancer {
                    return self.appliquer(ActionConfig::Bas);
                }
                return match self.config.graine() {
                    Ok(_) => Some(Sortie::Lancer(self.config.clone())),
                    Err(erreur) => {
                        self.erreur = Some(erreur);
                        None
                    }
                };
            }
            ActionConfig::Quitter => return Some(Sortie::Quitter),
        }
        None
    }

    /// ← / → sur un champ à valeurs : change la valeur (sans effet sur un
    /// champ texte ou sur « Lancer »)
    fn changer(&mut self, plus: bool) {
        match self.champ_courant() {
            Champ::NombreAdversaires => {
                let adversaires = &mut self.config.adversaires;
                if plus && adversaires.len() < *ADVERSAIRES.end() {
                    adversaires.push(ConfigAdversaire::par_defaut(adversaires.len() + 1));
                } else if !plus && adversaires.len() > *ADVERSAIRES.start() {
                    adversaires.pop();
                }
            }
            Champ::Type(i) => {
                let adversaire = &mut self.config.adversaires[i];
                adversaire.type_adversaire = adversaire.type_adversaire.suivant();
            }
            Champ::Simulations(i) => {
                let simulations = &mut self.config.adversaires[i].simulations;
                let position = SIMULATIONS
                    .iter()
                    .position(|s| s >= simulations)
                    .unwrap_or(SIMULATIONS.len() - 1);
                let position = if plus {
                    (position + 1).min(SIMULATIONS.len() - 1)
                } else {
                    position.saturating_sub(1)
                };
                *simulations = SIMULATIONS[position];
            }
            Champ::Suggestions => self.config.suggestions = !self.config.suggestions,
            Champ::NomHumain | Champ::NomAdversaire(_) | Champ::Graine | Champ::Lancer => {}
        }
    }
}

#[cfg(test)]
mod tests;
