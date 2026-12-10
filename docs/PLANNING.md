# Planning d'avancement

Dernière mise à jour : 2026-12-10  
Dernier commit connu : `befb3c7 Add PlayerSet bitmask`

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
- Phase 1 : en cours, environ 85 %.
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

Reste en phase 1 :

- [ ] `Player`
- [ ] `Bank`, `Market`, `Decks`
- [ ] `State` (structure agrégée, créée dès la phase 1)
- [ ] Setup 2–4 joueurs
- [ ] Tests de setup et de déterminisme

## Décisions de travail

- **`State` est introduit en phase 1**, pas en phase 2 : structure agrégée minimale (joueurs, banque, marché, decks, nobles), complétée en phase 2 par les champs que les règles exigent. Motif : mesurer le budget d'ADR 0012 (≤ 512 octets, `Copy`) au fur et à mesure des ajouts, plutôt que de le découvrir à la fin. Décision du 2026-12-10 ; pas d'ADR tant que la structure n'impose pas de contrainte forte.

## Planning prévisionnel

| Phase | Contenu | Séances estimées | Statut | Séances réelles |
|---|---|---:|---|---:|
| Fin phase 1 | Config, Player, Bank, Market, Decks, State, setup, tests | 3–5 | en cours | 4 séances (11 h 35) |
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
| 3 | `Player` | jetons, bonus, points, cartes achetées/réservées (`ArrayVec`) | 1–2 | à faire |
| 4 | `Bank`, `Market`, `Decks` | compteurs, marché 4×3, decks 40/30/20 | 1–2 | à faire |
| 5 | `State` | agrégat minimal, `Copy`, budget `size_of` mesuré | 0–1 | à faire |
| 6 | Setup + tests | mélange déterministe, distribution, nobles, conservation | 2–3 | à faire |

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
| 5 |  |  |  |  |  |  |

Le suivi commence le 2026-11-19. Les séances antérieures ne sont pas comptées.  
Les estimations en séances supposent des séances standard de 1,5–2 h.  
Une séance de 5 h correspond à environ 2,5–3 séances standard.

Calibrage après 2 séances : 7 h 14 cumulées. Le pas `PlayerCount` (type, conversion faillible, erreur typée, 6 tests) a pris 2 h 14, soit environ 1,2 séance standard pour une estimation de 1 — léger dépassement, cohérent avec l'apprentissage des traits de conversion. Séance 3 (`Config`) : 21 min — cohérent avec un type sans invariant, seulement un champ et trois tests.

Séance 4 : 4 h pour `PlayerId` + `PlayerSet`, contre 1–2 séances estimées, soit ~2,3 séances standard. Le dépassement vient de deux erreurs de conception (itérateur qui consomme l'ensemble, champ de `PlayerId` rouvert pour contourner l'encapsulation) et du temps passé hors code sur le skill. Les pas qui ne réutilisent pas un patron connu coûtent environ 2× l'estimation initiale.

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
