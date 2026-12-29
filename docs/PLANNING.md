# Planning d'avancement

Dernière mise à jour : 2026-12-28  
Dernier commit connu : `fcef0b3 Simplify index mappings, iterators and reserve_card return`

## Règle de suivi

- Une **séance standard** = environ 1,5 à 2 heures : un petit pas, des tests, un commit.
- Une séance plus longue (par exemple 5 h) compte pour environ 2,5 à 3 séances standard. Toujours noter la durée réelle.
- En fin de séance, noter :
  - la durée réelle ;
  - le commit de début et le commit de fin ;
  - l'étape terminée ;
  - les blocages, détours et décisions.
- Ne jamais inventer une durée : si elle n'est pas donnée, écrire `à renseigner`.
- Recalculer la projection après quelques séances, pas à chaque petite modification.

## État actuel

- Phase 0 : terminée.
- Phase 1 : terminée.
- Phase 2 : pas commencée.

Déjà fait :

- [x] `Gem`, `Level`
- [x] `Token`
- [x] `TokenCounts`
- [x] `GemCounts`
- [x] `Card`, `CardId`
- [x] `Noble`, `NobleId`
- [x] RNG reproductible (`seed`, `below`, `shuffle`, golden tests)
- [x] Catalogue RON (90 cartes, 10 nobles) + chargeur + tests
- [x] `PlayerCount` (2–4 joueurs) + conversion faillible `TryFrom<u8>`
- [x] `Config` (nombre de joueurs, champ public, pas d'invariant)
- [x] `PlayerId` (`game-core`, `TryFrom<u8>`, `from_index` interne)
- [x] `PlayerSet` (masque `u16`, `iter()` non destructif, 2 octets)
- [x] `Player` (jetons, bonus, points, achats, réservations en tableau fixe, 20 octets)
- [x] `Bank` (newtype `TokenCounts`, validation par construction via `PlayerCount`, totaux 40/30/25)
- [x] `Market` (`[[Option<CardId>; 4]; 3]`, accès par niveau et par emplacement, 24 octets)
- [x] `Decks` (`[Deck; 3]` indexé par `Level`, curseur `top` croissant + `size`, `draw`/`peek`/`is_empty`)
- [x] `State` (agrégat `Copy`, `players` `[Player; 4]`, `bank`, `market`, `decks`, `nobles` `[Option<NobleId>; 5]`, 247 octets)
- [x] Setup 2–4 joueurs (mélange déterministe, distribution du marché, nobles)
- [x] Tests de setup et de déterminisme

## Décisions de travail

- **`State` est introduit en phase 1**, pas en phase 2 : structure agrégée minimale (joueurs, banque, marché, decks, nobles), complétée en phase 2 par les champs que les règles exigent. Motif : mesurer le budget d'ADR 0012 (≤ 512 octets, `Copy`) au fur et à mesure des ajouts, plutôt que de le découvrir à la fin. Décision du 2026-12-10 ; pas d'ADR tant que la structure n'impose pas de contrainte forte.

- **Réservations en tableau fixe, pas `ArrayVec`.** `arrayvec::ArrayVec` implémente `Drop`, donc ne peut jamais être `Copy` : incompatible avec la contrainte centrale de l'ADR 0012. Le sketch « `reserved: ArrayVec<ReservedCard, 3>` » est intenable tel quel ; les réservations sont stockées en `[Option<ReservedCard>; 3]` + compteur `u8`, et les decks suivront probablement le pattern « tableau fixe + curseur » déjà prévu par l'ADR. Amend de l'ADR 0012 appliqué le même jour (tableaux fixes uniquement, `ArrayVec` rejeté).

## Améliorations phase 1 (à faire avant la phase 2)

Revue du 2026-12-28, avant d'attaquer la phase 2 :

- [x] **Le setup doit lire le catalogue** (`catalog()`), pas reconstruire les cartes/nobles avec des plages en dur (`0..40`, `40..70`, `70..90`, `0..10`). Le catalogue est la source de vérité (ADR 0013) ; le setup doit le filtrer par `Level`. C'est le point le plus important.
- [x] **Éliminer la duplication** des trois blocs quasi identiques dans `setup::decks` (même `map`/`collect`, seules les bornes changent) — en filtrant le catalogue par niveau.
- [x] **Clarifier l'intention RNG** : `decks()` et `nobles()` réinitialisent chacun `rng_from_seed(seed)` avec le même seed. Décider si nobles et decks sont mélangés indépendamment du même seed, ou séquentiellement avec un seul RNG — et le documenter (affecte la reproductibilité exacte).
- [x] **Nommage** : dans `setup()`, `let nobles = &nobles(seed, config)` masque la fonction `nobles` (shadowing) — renommer la variable.
- [x] **Test de conservation** : dans `setup_preserves_all_cards_per_level`, `let mut state = state;` modifie l'état helper pour vider les decks — utiliser une copie dédiée, plus claire.

### Évolutions d'apprentissage (comblement de trous)

Décidé le 2026-12-28, à intégrer au projet quand les phases le réclament :

- [ ] **`Deck` implémente `Iterator`** (au lieu de `draw`/`peek`) : apprendre à *écrire* un trait d'itérateur (pas juste l'utiliser), dans un type déjà connu. Améliore l'API de `Decks`. À faire pendant la phase 2, quand on manipule le deck (défausse, pioche).
- [ ] **`thiserror` pour les erreurs** (phase 2) : utiliser `thiserror` (standard idiomatique) pour définir les types d'erreur de `Game`/`apply`/`legal_actions`, au lieu de les écrire à la main. Apprend les chaînes d'erreur et le contexte proprement. **Nécessite l'ajout de la dépendance `thiserror`** — à valider explicitement quand on l'ajoutera.

## Apprentissage Rust en parallèle (hors séances du projet)

Décidé le 2026-12-28. Objectif : combler les notions que Splendor n'enseigne pas (async, réseau, `Arc`, concurrence, erreurs réseau) en les pratiquant **dans** le projet, via un serveur pédagogique. Deux serveurs distincts, à deux époques :

1. **Mini-serveur IA pédagogique** (après la phase 3) : serveur HTTP écrit **à la main**, comme le chapitre 20 du Rust Book, reposant sur `tokio` (runtime async, inévitable) + `serde`, **sans** framework type axum. Il héberge l'IA à distance : le client CLI local envoie un `Decision` (view + actions légales), le serveur (qui embarque le crate `splendor`) simule et renvoie l'action. Permet d'apprendre : `tokio`/async, gestion des connexions et du parsing HTTP à la main, `serde`, erreurs réseau, état partagé (`Arc`) minimal. **Véhicule d'apprentissage, jetable** — il ne fait pas avancer le produit (le CLI local suffit) et sera remplacé par le serveur de la phase 9.
2. **Serveur définitif** (phase 9) : `axum` + WebSocket + `sqlx`, multijoueur en ligne, reconnection. Utilise des bibliothèques spécialisées qui délèguent le routing, les connexions et le SQL.

Note d'architecture : pour qu'une IA « joue » à distance, le moteur doit être présent là où l'IA tourne (l'agent simule des états en interne). Donc le serveur embarque le crate `splendor` en dépendance ; seule la **localisation de l'état réel de la partie** (côté client CLI) diffère. Cohérent avec les `PlayerView` (ADR 0006) et la déterminisation (ADR 0009).

Le choix de l'IA à distance est **pédagogique, pas produit** : distancer l'IA n'apporte rien au produit (le moteur est déjà là des deux côtés), mais force à toucher async/réseau/`Arc` que le moteur local n'utilise jamais.

## Planning prévisionnel

| Phase | Contenu | Séances estimées | Statut | Séances réelles |
|---|---|---:|---|---:|
| Fin phase 1 | Config, Player, Bank, Market, Decks, State, setup, tests | 3–5 | **terminée** | 13 séances (26 h 50) |
| Phase 2 | `Game`/`Decision`, actions légales, `apply`, défausse, nobles, fin de partie, vues | 10–15 | à faire | 0 |
| Phase 3 | CLI jouable : rendu, saisie, hot-seat, agent aléatoire | 5–7 | à faire | 0 |
| Phase 4 | Invariants, simulateur, benchmarks | 3–4 | à faire | 0 |
| Phase 5 | Records : sauvegarde, reprise, replay | 2–3 | à faire | 0 |
| Phase 6 | IA greedy | 3–4 | à faire | 0 |

### Jalons

| Jalon | Séances cumulées estimées |
|---|---:|
| Fin phase 1 | 3–5 |
| Premier jeu jouable (fin phase 3) | 18–27 |
| MVP (fin phase 6) | 26–38 |
| MVP avec marge de 10–20 % | 29–46 |

## Détail des prochaines séances

| # | Étape | Objectif | Séances estimées | Statut |
|---:|---|---|---:|---|
| 1 | `Config` + `PlayerCount` | 2–4 joueurs, validation, tests | 1 | fait |
| 2 | `PlayerId` + `PlayerSet` | identifiant borné, masque `u16`, itération non destructive | 1–2 | fait |
| 3 | `Player` | jetons, bonus, points, cartes achetées/réservées (`ArrayVec`) | 1–2 | fait |
| 4 | `Bank`, `Market`, `Decks` | compteurs, marché 4×3, decks 40/30/20 | 1–2 | fait (à committer) |
| 5 | `State` | agrégat minimal, `Copy`, budget `size_of` mesuré | 0–1 | fait |
| 6 | Setup + tests | mélange déterministe, distribution, nobles, conservation | 2–3 | fait |

## Phase 2 — séquencement proposé

Découpage proposé du 2026-12-28 (≈ 12–15 séances, cohérent avec l'estimation 10–15 du plan). Ordre : types génériques → contrat → règles Splendor → vues → intégration → tests.

| # | Étape | Contenu | Séances | Statut |
|---:|---|---|---:|---|
| 1 | Types génériques du contrat (`game-core`) | `DecisionId(u32)`, `Status<Outcome>`, `Outcome` (tableau fixe + serde custom tranche), `Decision<View, Action>`, serde custom `PlayerSet` (liste). Ajout de `serde` à `game-core`. | 1–2 | à faire |
| 2 | Le trait `Game` | Contrat complet (types associés + bounds), `ApplyError`, `Error` (`thiserror`). | 1 | à faire |
| 3 | `Action` Splendor + `Phase` | Enum `Action` (prendre 3, prendre 2 identiques, réserver, acheter, passer) ; état interne `Phase { Main, Discard, ChooseNoble }`. | 1 | à faire |
| 4 | `legal_actions_into` | Actions légales de l'action principale, ordre déterministe, `Pass` si rien d'autre. | 2 | à faire |
| 5 | `apply` (action principale) | Application atomique : prendre, réserver, acheter, passer. Vérifie joueur attendu / `DecisionId` / légalité avant de muter. | 2 | à faire |
| 6 | Défausse (décision de suivi) | Si > 10 jetons après l'action, décision séparée de défausse (`Deck: Iterator` à ce moment). | 1 | à faire |
| 7 | Choix du noble (décision de suivi) | Éligibilité en fin de tour, choix si plusieurs, max 1 par tour. | 1 | à faire |
| 8 | Fin de partie + `Outcome` | 15 points → manche complétée ; vainqueur, départage (moins de cartes achetées), victoire partagée. | 1 | à faire |
| 9 | `View` (PlayerView) | Cache le contenu/ordre des decks, les réservations face cachée des autres ; montre le public. | 1 | à faire |
| 10 | `impl Game for Splendor` | Câbler `new`, `status`, `decision_for`, `legal_actions_into`, `apply`, `view`. | 1 | à faire |
| 11 | Tests transverses + règles ouvertes | Atomicité, actions légales jamais vides, déterminisme, vues sans fuite ; trancher « tous les joueurs passent en boucle ». | 1–2 | à faire |

Dépendances : étapes 1–2 avant tout le reste ; 3 avant 4–5 ; 6–7 après 5 ; 8 après 5–7 ; 9 peut se faire en parallèle de 4–8 ; 10 après tout le reste ; 11 en dernier.

Points d'attention : étape 4 (`legal_actions_into`) la plus grosse (règles de légalité) ; étape 5 (`apply`) délicate (mutation cohérente de plusieurs champs de `State` + atomicité) ; étape 9 (`View`) a une question ouverte du spike (exposer le multiset des cartes non vues, ou le dériver du catalogue ?).

## Journal des séances

Modèle de ligne :

```text
| N | Date | Durée | Commit début | Commit fin | Étape terminée | Notes |
```

| # | Date | Durée | Commit début | Commit fin | Étape terminée | Notes |
|---:|---|---|---|---|---|---|
| 1 | 2026-11-19 | 5 h | `eaa1413` | `358824b` | Catalogue, tests, planning | Séance longue, ~2,5–3 séances standard |
| 2 | 2026-11-26 | 2 h 14 | `d0b223c` | `d34f546` | `PlayerCount` + `TryFrom<u8>` + erreur typée | 19 h 24 → 21 h 38 ; `Config` reporté |
| 3 | 2026-11-26 | 21 min | `cee4bda` | `1896c94` | `Config` (nombre de joueurs) + 3 tests | 21 h 38 → 21 h 59, reprise immédiate |
| 4 | 2026-12-10 | 4 h | `908a8f6` | `befb3c7` | `PlayerId` + `PlayerSet` (26 tests) | 20 h → 00 h (11 déc.) ; détours : skill Zed, itérateur destructif, `PlayerId` rouvert |
| 5 | 2026-12-12 | 1 h 45 | `b27c92d` | `3f553fa` | `Player` (réservations en tableau fixe) | 23 h 20 → 01 h 05 (13 déc.) ; `ArrayVec` incompatible avec `Copy` (implémente `Drop`) ; détour `Default` sur `CardId` puis annulé |
| 6 | 2026-12-26 | 1 h | `0272ac9` | `8d7fdf9` | `Bank` (validation par construction via `PlayerCount`) | 55 tests ; totaux 40/30/25 (ADR 0013) ; nom de champ harmonisé `tokens` |
| 7 | 2026-12-26 | 1 h | `f619bc9` | `0cab6b0` | `Market` (accès par niveau et par emplacement) | 58 tests ; 24 octets ; constantes `SLOTS_PER_LEVEL`/`NUMBER_OF_LEVELS` |
| 8 | 2026-12-26 | 3 h | `44b80fe` | `1f61b62` | `Decks` (curseur, `Decks::new`, tests) | 3 h ≈ 2 séances standard ; 61 tests ; `size` stocké dans `Deck` ; `Vec` transitoire au setup ; `&[CardId]` plutôt que `&Vec` ; `map` produit un itérateur pas un tableau fixe |
| 9 | 2026-12-26 | 2 h 30 | `92c2579` | `fb94c95` | `State` (agrégat `Copy`) | 2 h 30 ≈ 1,5 séance standard ; 65 tests ; `size_of` 247 octets (cible 512) ; `nobles` en `[Option<NobleId>; 5]` + `Config::noble_count()` ; type `Nobles` finalement supprimé ; pièges : variable shadowing, `collect` → tableau fixe, double `Some` |
| 10 | 2026-12-28 | 2 h | `b038825` | `0ab8f76` | Setup (mélange, distribution du marché, nobles, conservation) | 70 tests ; test d'intégrité par niveau (marché + deck = toutes les cartes) ; `Market::set_at` ajouté ; accesseurs `pub(crate)` sur `State` (ADR 0006) ; pas de garde de conservation (cohérent avec `Decks::new`) |
| 11 | 2026-12-28 | 1 h | `905ce6d` | `d48c862` | Améliorations setup (catalogue, RNG séquentiel) | 70 tests ; `cards_of_level` lit `catalog()` ; `nobles` lit `catalog().nobles` ; RNG unique passé en `&mut ChaCha8Rng` (séquentiel) ; `rand_chacha` ajouté en dépendance directe ; piège : `mut x: &T` vs `x: &mut T` |
| 12 | 2026-12-28 | 3 h | `c2e2e65` | `fcef0b3` | Revue complète du code + améliorations de design et simplifications | 72 tests ; `State::market()` → `&mut Market` ; `Config::gem_count()` ; `Slot` newtype validé (champ privé, `Slot::new -> Option`, derives, 2 tests) ; `Player` encapsulé (champs privés + accesseurs) ; simplifications : `Gem::index` = `self as usize`, `Market::get_level` = `self.0[level.index()]`, `State::new` nobles via `from_fn`, `PlayerSet::new` supprimé, `total()` en itérateur, `reserve_card` → `bool`, `MAX_SIZE_OF_DECK`, `nobles` `truncate` |

Le suivi commence le 2026-11-19. Les séances antérieures ne sont pas comptées.  
Les estimations en séances supposent des séances standard de 1,5–2 h.  
Une séance de 5 h correspond à environ 2,5–3 séances standard.

Calibrage après 2 séances : 7 h 14 cumulées. Le pas `PlayerCount` (type, conversion faillible, erreur typée, 6 tests) a pris 2 h 14, soit environ 1,2 séance standard pour une estimation de 1 — léger dépassement, cohérent avec l'apprentissage des traits de conversion. Séance 3 (`Config`) : 21 min — cohérent avec un type sans invariant, seulement un champ et trois tests.

Séance 4 : 4 h pour `PlayerId` + `PlayerSet`, contre 1–2 séances estimées, soit ~2,3 séances standard. Le dépassement vient de deux erreurs de conception (itérateur qui consomme l'ensemble, champ de `PlayerId` rouvert pour contourner l'encapsulation) et du temps passé hors code sur le skill. Les pas qui ne réutilisent pas un patron connu coûtent environ 2× l'estimation initiale.

Séance 5 : 1 h 45 pour `Player`, dans la fourchette estimée (1–2 séances standard) — premier pas qui tient dans l'estimation, parce qu'il réutilise des patrons connus (`TokenCounts`, `GemCounts`, conventions de tests du crate). L'imprévu (`ArrayVec` incompatible avec `Copy`) a été tranché en discussion avant de gaspiller du code.

Séance 6 : 1 h pour `Bank` — le plus simple des conteneurs, nouveau type autour de `TokenCounts` + validation par construction via `PlayerCount`. Coûte moins d'une séance standard, cohérent avec le patron « type mince réutilisant un type connu ».

Séance 7 : 1 h pour `Market` — type `[[Option<CardId>; 4]; 3]` imposé par l'ADR 0012, lecture seule en phase 1. Points de design : pas de surcharge de méthodes en Rust (deux noms distincts `get_level`/`get_at`), bornes de `slot` gérées par retour `Option`, dimensions nommées par constantes. Patron « conteneur de lecture ».

Séance 8 (decks, 2 séances) : `Decks` est le plus délicat des conteneurs, pas prévu par un patron existant. Coût environ 2× l'estimation, conforme au constat des séances 4/5 (« les pas qui ne réutilisent pas un patron connu coûtent ~2× »). Points de design : curseur `top` croissant vs compteur décroissant (choix `top`, cohérent avec `Player.n_reserved`), `size` stocké dans `Deck`, `Vec` transitoire au setup (autorisé, ADR 0012 ne vise que l'état), `&[CardId]` vs `&Vec`, et l'erreur `map` produit un itérateur pas un tableau fixe.

Séance 9 : 2 h 30 pour `State` — l'agrégat, estimé 0–1 séance mais gonflé par les allers-retours de design. Le type `Nobles` a été créé puis supprimé (décision : `[Option<NobleId>; 5]` en ligne, cohérent avec `players`, source de vérité du nombre dans `Config::noble_count()`). Pièges pédagogiques rencontrés : variable shadowing (E0506), `collect` ne produit pas un tableau fixe (énumérer explicitement), double `Some` dans les assertions. `size_of` mesuré à 247 octets, bien sous la cible 512. Question de design restée ouverte : qui valide le nombre de nobles par rapport aux joueurs (`State::new` ou le setup) ?

Séance 10 : 2 h pour terminer le setup — production des 3 decks mélangés, distribution du marché (`Market::set_at` ajouté), sélection des nobles, `State::new` enrichi. Décisions : pas de garde de conservation dans `State::new` (cohérent avec `Decks::new` : le setup est responsable des règles), accesseurs d'état en `pub(crate)` pour respecter l'ADR 0006 (les crates externes ne voient que des vues, jamais l'état complet). Pièges : retourner une référence vers une variable locale, `collect` → `Vec` pas tableau, `vec![0..40]` vs `(0..40)`, `sort_by_key` sur une référence. Phase 1 terminée.

Séance 11 : 1 h pour les 5 améliorations du setup issues de la revue. Le setup lit désormais le catalogue (cartes + nobles) au lieu de plages en dur ; helper `cards_of_level` ; RNG séquentiel unique passé en `&mut ChaCha8Rng` entre `decks` et `nobles` (décision : un seul flux, reproductible) ; `rand_chacha` ajouté en dépendance directe. Piège Rust : `mut x: &T` (liaison mutable) vs `x: &mut T` (référence mutable) — le `mut` doit être dans le type pour modifier le pointé ; reborrow automatique quand on passe un `&mut` déjà emprunté.

Séance 12 : 3 h pour une revue complète du code de la phase 1 et ses améliorations. Points de design corrigés : `State::market()` retournait une copie (piège de mutation perdue) → `&mut Market` ; règles « par nombre de joueurs » centralisées dans `Config` (`noble_count`, `gem_count`) ; `Market::set_at` ne vérifiait pas les bornes → newtype `Slot` validé ; `Player` exposait ses champs → encapsulé. Simplifications : `Gem::index` = `self as usize`, `Market::get_level` = `self.0[level.index()]`, `State::new` nobles via `array::from_fn`, `PlayerSet::new` supprimé, `total()` en itérateur, `reserve_card` → `bool`, `MAX_SIZE_OF_DECK`, `nobles` `truncate`. Restent non traités (par choix) : placeholders `ai`/`cli` (à nettoyer au démarrage des crates), duplication `TokenCounts`/`GemCounts` (à retarder, phase 7).

## Projection après quelques séances

Quand 3 à 5 séances sont renseignées :

1. comparer les séances réelles aux séances estimées pour les étapes terminées ;
2. calculer un ratio :

```text
ratio = séances réelles / séances estimées
projection restante = séances restantes estimées × ratio
```

3. ajuster la colonne « Séances estimées » du tableau principal ;
4. garder une marge de 10 à 20 %.

## Rappel de fin de séance

À chaque fin de séance, donner :

- la durée totale ;
- le commit de début et le commit de fin ;
- l'étape terminée ;
- les blocages ou détours ;
- ce qui reste pour la prochaine séance.

L'assistant doit demander ces informations et mettre ce fichier à jour.
