//! Interface terminal (ratatui) pour jouer au Rummikub contre les IA.
//! S'appuie uniquement sur l'API publique de `rummikub_core` : l'affichage
//! part toujours de la vue du joueur humain (`Partie::vue_pour`), les mains
//! adverses ne sont donc jamais lisibles.
//!
//! La logique (état de l'appli, actions) est séparée du rendu et des
//! entrées clavier : elle se teste sans terminal.

// Naming français délibéré : le lint non_snake_case reste désactivé ici aussi.
#![allow(non_snake_case)]

pub mod adversaires;
pub mod app;
pub mod brouillon;
pub mod config;
pub mod entrees;
pub mod rendu;
