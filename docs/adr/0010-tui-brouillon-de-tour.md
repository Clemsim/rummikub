# ADR 0010 : Le tour de l'humain dans le TUI, un brouillon soumis d'un coup

- Statut : accepté
- Date : 2026-12-09

## Contexte

Le crate `rummikub-tui` permet à un humain de jouer contre les IA dans le
terminal (ratatui). Il faut décider comment l'humain construit son tour.

L'énumération des coups (`coups_possibles`) ne couvre volontairement qu'une
partie de l'espace (ADR 0002) : pas de pose initiale en trois petites
combinaisons, pas de remaniement libre du plateau. Choisir son coup dans
cette liste priverait l'humain de coups légaux que les règles autorisent.

Le core, lui, accepte n'importe quel état de plateau légal via
`poser_combinaisons` et `soumettre_plateau`, et sait annuler un tour.

## Décision

- **Brouillon local** : pendant son tour, l'humain édite une copie du plateau
  et de sa main (module `brouillon`). Il sélectionne des tuiles et les
  déplace entre la main et les combinaisons, crée des combinaisons, en coupe.
  La `Partie` n'est pas touchée pendant l'édition.
- **Une seule soumission** à la validation : avant la pose initiale, les
  nouvelles combinaisons via `poser_combinaisons` ; après, l'état complet du
  plateau via `soumettre_plateau`. Suit `terminer_tour`. Un refus du core
  annule le tour côté partie et laisse le brouillon intact pour corriger.
- **Garde-fous locaux**, pour guider avant la validation (le core reste
  l'arbitre final) : combinaisons du plateau verrouillées avant la pose
  initiale ; une tuile venue du plateau ne peut pas rejoindre la main ;
  validité affichée en direct pour les combinaisons nouvelles ou remaniées ;
  compteur des 30 points ; au moins une tuile de la main doit être posée.
- **Information cachée** : le brouillon se construit depuis
  `Partie::vue_pour(id_humain)`, comme tout l'affichage.
- **Sièges** `Humain` / `Ia(Adversaire)` plutôt que « le joueur 0 est
  humain » : plusieurs humains sur le même terminal (avec un écran de
  passage de clavier qui cache les mains) pourront venir plus tard sans
  changer le modèle.
- Les IA jouent dans un thread sur une copie de la partie ; leur stratégie
  reste dans `rummikub-ia` (le TUI observe le tour via `jouer_tour_observe`
  pour journaliser chaque coup, sans dupliquer la stratégie).

## Conséquences

- L'humain a accès à tous les coups légaux, y compris ceux que
  l'énumération ne couvre pas.
- Les suggestions (`?`, depuis `coups_possibles`) sont une **option de la
  partie, désactivée par défaut** (c'est une aide). Elles s'appliquent au
  brouillon sans limiter le jeu. Brouillon valide : elles sont calculées
  depuis le brouillon déjà joué (sur une copie de la partie) et s'y
  ajoutent, ce qui permet d'en enchaîner plusieurs dans le même tour, comme
  les IA enchaînent leurs coups ; avant la pose initiale, seules des poses
  complémentaires sont proposées (le plateau reste intouchable pendant ce
  tour). Brouillon intact ou invalide : elles partent du début de tour et
  le remplacent. Les doublons visuels (deux exemplaires d'une même tuile)
  sont fusionnés.
- Des tests d'intégration rejouent via le brouillon les poses du bot
  heuristique, puis des suggestions enchaînées (poses et remaniements), sur
  plusieurs parties : chaque soumission doit être acceptée par le core.

## Remarque sur le core (corrigée)

`terminer_tour` considérait qu'un joueur « avait joué » dès que le plateau
différait du début de tour : un simple réarrangement, sans tuile venue de la
main, évitait la pioche et remettait à zéro le compteur de blocage (ADR
0004). Le core se base désormais sur la main (`a_deja_joue_ce_tour` : la
main a diminué) et un tour terminé sans pose restaure le plateau du début
de tour. Les IA n'étaient pas concernées (toutes leurs manipulations posent
une tuile de la main) : 30 parties heuristique contre ISMCTS à graine fixe
donnent des résultats identiques avant et après la correction.
