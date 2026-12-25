use rand::Rng;

use crate::net::protocol::{BotConfig, BotDifficulty, Card, Suit};

use super::deck::card_beats;
use super::durak::DurakEngine;

#[derive(Debug, Clone)]
pub enum BotAction {
    Attack(Vec<String>),
    Defend { pair_index: usize, card_id: String },
    Transfer(String),
    Pass,
    Take,
}

fn card_cost(card: &Card, trump: Suit, deck_left: usize, hand_len: usize) -> f32 {
    if card.joker {
        return 62.0;
    }
    let rank = card.rank as f32;
    if card.suit == trump {
        let endgame = if deck_left <= 6 { 10.0 } else { 5.0 };
        let short_hand = if hand_len <= 2 { 4.0 } else { 0.0 };
        rank + 8.0 + endgame + short_hand
    } else if deck_left <= 4 && hand_len <= 3 {
        rank + 2.0
    } else {
        rank
    }
}

fn roll_jitter(cfg: &BotConfig, scale: f32) -> f32 {
    if cfg.luck_jitter <= 0.0 {
        0.0
    } else {
        let mut rng = rand::thread_rng();
        rng.gen_range(-cfg.luck_jitter..=cfg.luck_jitter) * scale
    }
}

#[derive(Clone)]
struct DefensePlan {
    cost: f32,
    assign: Vec<(usize, String)>,
}

fn plan_defense_rec(
    engine: &DurakEngine,
    actor_idx: usize,
    pairs: &[usize],
    pos: usize,
    used: &mut [bool],
    current: &mut Vec<(usize, String)>,
    current_cost: f32,
    best: &mut Option<DefensePlan>,
) {
    if let Some(b) = best {
        if current_cost >= b.cost {
            return;
        }
    }
    if pos == pairs.len() {
        let plan = DefensePlan {
            cost: current_cost,
            assign: current.clone(),
        };
        if best.as_ref().map(|b| plan.cost < b.cost).unwrap_or(true) {
            *best = Some(plan);
        }
        return;
    }
    let pair_idx = pairs[pos];
    let Some(pair) = engine.table_pairs.get(pair_idx) else {
        return;
    };
    let trump = engine.trump.unwrap_or(Suit::Hearts);
    let hand = &engine.players[actor_idx].hand;
    let deck_left = engine.deck.len();
    let hand_len = hand.len();
    for (ci, card) in hand.iter().enumerate() {
        if used[ci] || !card_beats(&pair.attack, card, trump) {
            continue;
        }
        used[ci] = true;
        let cost = card_cost(card, trump, deck_left, hand_len);
        current.push((pair_idx, card.id.clone()));
        plan_defense_rec(
            engine,
            actor_idx,
            pairs,
            pos + 1,
            used,
            current,
            current_cost + cost,
            best,
        );
        current.pop();
        used[ci] = false;
    }
}

fn best_defense_plan(engine: &DurakEngine, actor_idx: usize, pairs: &[usize]) -> Option<DefensePlan> {
    let mut used = vec![false; engine.players[actor_idx].hand.len()];
    let mut current = Vec::new();
    let mut best = None;
    plan_defense_rec(
        engine,
        actor_idx,
        pairs,
        0,
        &mut used,
        &mut current,
        0.0,
        &mut best,
    );
    best
}

/// Decides the next move for a Durak bot. The caller guarantees that
/// `bot_id` is the current actor.
pub fn decide_durak_move(engine: &DurakEngine, bot_id: &str, cfg: &BotConfig) -> BotAction {
    let Some(bot_idx) = engine.players.iter().position(|p| p.id == bot_id) else {
        return BotAction::Pass;
    };
    let Some(trump) = engine.trump else {
        return BotAction::Pass;
    };
    if engine.phase != "playing" || engine.turn_idx != bot_idx {
        return BotAction::Pass;
    }
    let hand = engine.players[bot_idx].hand.clone();
    if hand.is_empty() {
        return BotAction::Pass;
    }
    let deck_left = engine.deck.len();
    let is_defender = engine.defender_idx == bot_idx;

    if is_defender {
        let undefended: Vec<usize> = engine
            .table_pairs
            .iter()
            .enumerate()
            .filter(|(_, p)| p.defense.is_none())
            .map(|(i, _)| i)
            .collect();
        if undefended.is_empty() {
            return BotAction::Pass;
        }

        // Transfer before covering anything. Easy bots do it impulsively,
        // medium/hard bots prefer a cheap transfer card.
        if engine.rules.transferable
            && engine.table_pairs.iter().all(|p| p.defense.is_none())
        {
            let rank = engine.table_pairs[0].attack.rank;
            let candidates: Vec<(f32, &Card)> = hand
                .iter()
                .filter(|c| c.rank == rank && engine.can_transfer(bot_idx, c))
                .map(|c| (card_cost(c, trump, deck_left, hand.len()), c))
                .collect();
            if let Some((_, card)) = candidates.iter().min_by(|a, b| a.0.total_cmp(&b.0)) {
                let probability = match cfg.difficulty {
                    BotDifficulty::Easy => 0.28,
                    BotDifficulty::Medium => 0.7,
                    BotDifficulty::Hard => {
                        if card_cost(card, trump, deck_left, hand.len()) > 32.0 && !cfg.adaptive {
                            0.5
                        } else {
                            0.97
                        }
                    }
                };
                if cfg.difficulty == BotDifficulty::Hard && card_cost(card, trump, deck_left, hand.len()) > 55.0 {
                    // Don't throw away the Joker just to transfer a low card.
                } else if rand::thread_rng().gen_bool(probability) {
                    return BotAction::Transfer(card.id.clone());
                }
            }
        }

        match cfg.difficulty {
            BotDifficulty::Easy => {
                let pair_idx = undefended[0];
                let pair = &engine.table_pairs[pair_idx];
                let mut valid: Vec<&Card> = hand
                    .iter()
                    .filter(|c| card_beats(&pair.attack, c, trump))
                    .collect();
                if valid.is_empty() {
                    return BotAction::Take;
                }
                valid.sort_by(|a, b| {
                    card_cost(a, trump, deck_left, hand.len())
                        .total_cmp(&card_cost(b, trump, deck_left, hand.len()))
                });
                let pick = if rand::thread_rng().gen_bool(0.35) {
                    valid[valid.len() - 1]
                } else {
                    valid[rand::thread_rng().gen_range(0..valid.len())]
                };
                BotAction::Defend {
                    pair_index: pair_idx,
                    card_id: pick.id.clone(),
                }
            }
            BotDifficulty::Medium => {
                let pair_idx = undefended[0];
                let pair = &engine.table_pairs[pair_idx];
                let mut valid: Vec<(f32, &Card)> = hand
                    .iter()
                    .filter(|c| card_beats(&pair.attack, c, trump))
                    .map(|c| {
                        let mut score = card_cost(c, trump, deck_left, hand.len());
                        score += roll_jitter(cfg, 4.0);
                        (score, c)
                    })
                    .collect();
                if valid.is_empty() {
                    return BotAction::Take;
                }
                valid.sort_by(|a, b| a.0.total_cmp(&b.0));
                let pick = valid[0].1;
                // A medium bot may decide it's not worth burning a Joker for
                // one low card while the deck is still deep.
                if pick.joker && deck_left > 8 && hand.len() <= 6 {
                    return BotAction::Take;
                }
                BotAction::Defend {
                    pair_index: pair_idx,
                    card_id: pick.id.clone(),
                }
            }
            BotDifficulty::Hard => {
                let Some(plan) = best_defense_plan(engine, bot_idx, &undefended) else {
                    return BotAction::Take;
                };
                let mut threshold = 44.0;
                if deck_left <= 8 {
                    threshold += 50.0;
                }
                if hand.len() <= 3 {
                    threshold += 10.0;
                }
                if cfg.adaptive {
                    if deck_left > 12 && hand.len() >= 6 {
                        threshold += 5.0;
                    }
                    if deck_left <= 4 {
                        threshold += 18.0;
                    }
                }
                threshold += roll_jitter(cfg, 8.0);
                if plan.cost > threshold {
                    return BotAction::Take;
                }
                let (pair_index, card_id) = plan.assign[0].clone();
                BotAction::Defend {
                    pair_index,
                    card_id,
                }
            }
        }
    } else {
        // Attacker or co-attacker.
        if engine.table_pairs.is_empty() {
            let mut rng = rand::thread_rng();
            return match cfg.difficulty {
                BotDifficulty::Easy => {
                    let pick = if rng.gen_bool(0.55) {
                        hand.iter()
                            .max_by(|a, b| {
                                card_cost(a, trump, deck_left, hand.len())
                                    .total_cmp(&card_cost(b, trump, deck_left, hand.len()))
                            })
                            .unwrap()
                    } else {
                        &hand[rng.gen_range(0..hand.len())]
                    };
                    BotAction::Attack(vec![pick.id.clone()])
                }
                BotDifficulty::Medium => {
                    let mut sorted = hand.clone();
                    sorted.sort_by(|a, b| {
                        let sa = card_cost(a, trump, deck_left, hand.len()) + roll_jitter(cfg, 3.0);
                        let sb = card_cost(b, trump, deck_left, hand.len()) + roll_jitter(cfg, 3.0);
                        sa.total_cmp(&sb)
                    });
                    BotAction::Attack(vec![sorted[0].id.clone()])
                }
                BotDifficulty::Hard => {
                    let def_hand = engine.players[engine.defender_idx].hand.len();
                    let max_slots = engine.max_attack_slots().max(1);
                    let non_joker: Vec<&Card> = hand.iter().filter(|c| !c.joker).collect();
                    let non_trumps: Vec<&Card> = non_joker
                        .iter()
                        .copied()
                        .filter(|c| c.suit != trump)
                        .collect();
                    let pool: Vec<&Card> = if !non_trumps.is_empty() {
                        non_trumps
                    } else if !non_joker.is_empty() {
                        non_joker
                    } else {
                        hand.iter().collect()
                    };
                    let best_rank = pool
                        .iter()
                        .map(|c| c.rank)
                        .min()
                        .unwrap_or(hand[0].rank);
                    let mut same_rank: Vec<&Card> =
                        pool.iter().copied().filter(|c| c.rank == best_rank).collect();
                    same_rank.sort_by(|a, b| a.suit.code().cmp(b.suit.code()));
                    let mut take = 1usize;
                    if same_rank.len() >= 2
                        && same_rank[0].suit != trump
                        && !same_rank[0].joker
                        && same_rank[0].rank <= 11
                        && def_hand >= 2
                    {
                        take = same_rank.len().min(2);
                        if (cfg.adaptive || hand.len() <= 4) && same_rank[0].rank <= 9 && def_hand <= 3 {
                            take = same_rank.len().min(3);
                        }
                        take = take.min(max_slots).min(def_hand);
                    }
                    take = take.max(1).min(same_rank.len());
                    BotAction::Attack(
                        same_rank
                            .into_iter()
                            .take(take)
                            .map(|c| c.id.clone())
                            .collect(),
                    )
                }
            };
        }

        let all_beaten = engine.table_pairs.iter().all(|p| p.defense.is_some());
        let slots_left = engine
            .max_attack_slots()
            .saturating_sub(engine.table_pairs.len());
        if !all_beaten || slots_left == 0 {
            return BotAction::Pass;
        }

        let table_ranks = engine.table_ranks();
        let def_hand = engine.players[engine.defender_idx].hand.len();
        let mut candidates: Vec<&Card> = hand
            .iter()
            .filter(|c| table_ranks.contains(&c.rank))
            .collect();
        if candidates.is_empty() {
            return BotAction::Pass;
        }
        candidates.sort_by(|a, b| {
            card_cost(a, trump, deck_left, hand.len())
                .total_cmp(&card_cost(b, trump, deck_left, hand.len()))
        });

        let mut rng = rand::thread_rng();
        match cfg.difficulty {
            BotDifficulty::Easy => {
                if rng.gen_bool(0.5) {
                    BotAction::Pass
                } else {
                    let pick = candidates[rng.gen_range(0..candidates.len())];
                    BotAction::Attack(vec![pick.id.clone()])
                }
            }
            BotDifficulty::Medium => {
                let max_toss = if cfg.adaptive && def_hand <= 2 {
                    slots_left.min(2)
                } else {
                    1
                };
                let mut chosen: Vec<String> = Vec::new();
                let mut chosen_rank: Option<u8> = None;
                for c in candidates {
                    if chosen.len() >= max_toss {
                        break;
                    }
                    if c.suit == trump && deck_left > 6 {
                        continue;
                    }
                    if c.joker {
                        continue;
                    }
                    // A single toss must be one rank. The medium bot used to
                    // grab several table ranks at once once extra slots opened.
                    if let Some(rank) = chosen_rank {
                        if c.rank != rank {
                            continue;
                        }
                    } else {
                        chosen_rank = Some(c.rank);
                    }
                    chosen.push(c.id.clone());
                }
                if chosen.is_empty() {
                    BotAction::Pass
                } else {
                    BotAction::Attack(chosen)
                }
            }
            BotDifficulty::Hard => {
                let max_toss = if def_hand <= 2 {
                    slots_left
                } else {
                    slots_left.min(3)
                };
                let desired = if hand.len() <= 4 { max_toss } else { max_toss.min(2) };
                let mut chosen: Vec<String> = Vec::new();
                let mut total_cost = 0.0;
                // Only cards of one rank can be tossed in a single batch.
                let mut by_rank: std::collections::BTreeMap<u8, Vec<&Card>> =
                    std::collections::BTreeMap::new();
                for c in &candidates {
                    by_rank.entry(c.rank).or_default().push(c);
                }
                let mut best_group: Option<(f32, Vec<String>)> = None;
                for (_rank, cards) in by_rank {
                    let mut group: Vec<String> = Vec::new();
                    let mut group_cost = 0.0;
                    for c in cards {
                        if group.len() >= desired {
                            break;
                        }
                        let cost = card_cost(c, trump, deck_left, hand.len());
                        if c.joker && def_hand > 1 {
                            continue;
                        }
                        if c.suit == trump && deck_left > 8 && def_hand > 2 {
                            continue;
                        }
                        group.push(c.id.clone());
                        group_cost += cost;
                    }
                    if group.is_empty() {
                        continue;
                    }
                    // Finishing off a defender with one card is worth almost
                    // any price; otherwise stay within a sane card budget.
                    let budget = if def_hand <= 1 {
                        200.0
                    } else if deck_left <= 6 {
                        65.0
                    } else {
                        38.0
                    };
                    if group_cost <= budget
                        && best_group
                            .as_ref()
                            .map(|(c, _)| group_cost < *c)
                            .unwrap_or(true)
                    {
                        best_group = Some((group_cost, group));
                    }
                }
                if let Some((_, group)) = best_group {
                    total_cost += group.len() as f32;
                    chosen.extend(group);
                }
                let _ = total_cost;
                if chosen.is_empty() {
                    BotAction::Pass
                } else {
                    BotAction::Attack(chosen)
                }
            }
        }
    }
}
