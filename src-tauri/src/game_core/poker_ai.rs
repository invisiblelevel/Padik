use std::collections::HashSet;

use rand::Rng;

use crate::net::protocol::{BotConfig, BotDifficulty, Card, Suit};

use super::deck::ALL_SUITS;
use super::poker::{
    best_hand, hand_category_name, HandValue, PokerEngine, STREET_PREFLOP,
};

/// Bot decision for Texas Hold'em. Returns (action, target_total_bet_for_raise).
pub fn decide_poker_action(
    engine: &PokerEngine,
    bot_id: &str,
    cfg: &BotConfig,
) -> Result<(String, Option<u64>), String> {
    let idx = engine.player_index(bot_id)?;
    if engine.phase != "playing" || engine.action_idx != Some(idx) {
        return Err("Бот не может сейчас ходить".into());
    }
    let p = &engine.players[idx];
    let to_call = engine.current_bet.saturating_sub(p.current_bet);
    let pot: u64 = engine.players.iter().map(|x| x.total_contribution).sum();
    let opponents = engine
        .players
        .iter()
        .filter(|x| !x.folded && x.id != bot_id)
        .count()
        .max(1);
    let (min_to, max_to) = engine.legal_raise_bounds(idx);
    let can_raise = min_to > 0 && max_to >= min_to && p.stack > 0;
    let street = engine.street.clone();
    let preflop = street == STREET_PREFLOP;
    let jitter = roll_jitter(cfg, 0.045);
    let pot_odds = if to_call > 0 {
        to_call as f32 / (pot + to_call) as f32
    } else {
        0.0
    };
    let base_share = 1.0 / (opponents as f32 + 1.0);

    let equity = match cfg.difficulty {
        BotDifficulty::Easy => rough_strength(&p.hand, &engine.community) + jitter * 0.8,
        BotDifficulty::Medium => {
            let iters = if engine.community.is_empty() { 34 } else { 44 };
            estimate_equity(&p.hand, &engine.community, opponents, iters) + jitter
        }
        BotDifficulty::Hard => {
            let mut iters = if engine.community.is_empty() { 64 } else { 88 };
            if cfg.adaptive {
                iters += 16;
            }
            estimate_equity(&p.hand, &engine.community, opponents, iters) + jitter * 0.7
        }
    };
    let equity = equity.clamp(0.0, 1.0);
    let mut rng = rand::thread_rng();

    // Stack-depth aware aggression used by adaptive bots.
    let short_stack = p.stack <= engine.big_blind.saturating_mul(10).max(1);
    let stack_pressure = if p.stack > 0 {
        to_call as f32 / p.stack as f32
    } else {
        1.0
    };

    let make_raise = |fraction: f32, rng: &mut rand::rngs::ThreadRng| -> Option<u64> {
        choose_raise_target(engine, idx, fraction, rng)
    };

    match cfg.difficulty {
        BotDifficulty::Easy => {
            let r = rng.gen_range(0.0..1.0);
            if to_call == 0 {
                let bet_threshold = base_share + 0.26;
                if can_raise && equity > bet_threshold && r < 0.55 {
                    if let Some(t) = make_raise(0.42, &mut rng) {
                        return Ok(("raise".to_string(), Some(t)));
                    }
                }
                if can_raise && r < cfg.bluff_bias * 0.45 && equity > 0.14 {
                    if let Some(t) = make_raise(0.38, &mut rng) {
                        return Ok(("raise".to_string(), Some(t)));
                    }
                }
                Ok(("check".to_string(), None))
            } else {
                let call_ok = equity > pot_odds * 0.62 + 0.02
                    || r < 0.16
                    || (to_call <= engine.big_blind && equity > 0.22);
                if can_raise && equity > base_share + 0.34 && r < 0.35 {
                    if let Some(t) = make_raise(0.46, &mut rng) {
                        return Ok(("raise".to_string(), Some(t)));
                    }
                }
                if call_ok {
                    Ok(("call".to_string(), None))
                } else {
                    Ok(("fold".to_string(), None))
                }
            }
        }
        BotDifficulty::Medium => {
            let value_margin = if preflop { 0.13 } else { 0.15 };
            let value_threshold = base_share + value_margin;
            let raise_threshold = base_share + value_margin + 0.16 + (opponents as f32 - 1.0) * 0.025;

            if to_call == 0 {
                if can_raise && equity >= raise_threshold && rng.gen_bool(0.72) {
                    if let Some(t) = make_raise(0.58, &mut rng) {
                        return Ok(("raise".to_string(), Some(t)));
                    }
                }
                if can_raise
                    && equity > value_threshold
                    && equity < raise_threshold
                    && rng.gen_bool(0.6)
                {
                    if let Some(t) = make_raise(0.48, &mut rng) {
                        return Ok(("raise".to_string(), Some(t)));
                    }
                }
                if can_raise
                    && opponents <= 2
                    && rng.gen_bool((cfg.bluff_bias * 0.55) as f64)
                    && equity > base_share * 0.55
                {
                    if let Some(t) = make_raise(0.46, &mut rng) {
                        return Ok(("raise".to_string(), Some(t)));
                    }
                }
                Ok(("check".to_string(), None))
            } else {
                if short_stack && equity < pot_odds + 0.02 && equity < 0.47 {
                    return Ok(("fold".to_string(), None));
                }
                if can_raise && equity >= raise_threshold + 0.05 && rng.gen_bool(0.55) {
                    if let Some(t) = make_raise(0.68, &mut rng) {
                        return Ok(("raise".to_string(), Some(t)));
                    }
                }
                if equity >= pot_odds + 0.015 || stack_pressure < 0.035 || rng.gen_bool(0.06) {
                    Ok(("call".to_string(), None))
                } else {
                    Ok(("fold".to_string(), None))
                }
            }
        }
        BotDifficulty::Hard => {
            let aggressive_bonus = if cfg.adaptive {
                if short_stack {
                    0.015
                } else if opponents <= 2 {
                    0.025
                } else {
                    0.0
                }
            } else {
                0.0
            };
            let value_margin = if preflop { 0.09 } else { 0.1 };
            let value_threshold = base_share + value_margin;
            let raise_threshold = base_share + value_margin + 0.18 - aggressive_bonus;
            let fold_margin = 0.012 + if opponents > 2 { 0.018 } else { 0.0 };

            if to_call == 0 {
                if can_raise && equity >= raise_threshold && rng.gen_bool(0.82) {
                    let frac = if equity > base_share + 0.42 && p.stack > pot * 2 {
                        0.82
                    } else {
                        0.62
                    };
                    if let Some(t) = make_raise(frac, &mut rng) {
                        return Ok(("raise".to_string(), Some(t)));
                    }
                }
                if can_raise
                    && equity >= value_threshold
                    && equity < raise_threshold
                    && rng.gen_bool(0.66)
                {
                    if let Some(t) = make_raise(0.5, &mut rng) {
                        return Ok(("raise".to_string(), Some(t)));
                    }
                }
                // Deliberate occasional bluff when checked to, more often
                // against a small field. Never spew with total air.
                if can_raise
                    && opponents <= 2
                    && equity > base_share * 0.6
                    && rng.gen_bool((cfg.bluff_bias * 0.75) as f64)
                {
                    if let Some(t) = make_raise(0.55, &mut rng) {
                        return Ok(("raise".to_string(), Some(t)));
                    }
                }
                Ok(("check".to_string(), None))
            } else {
                // Against a huge bet, require a real equity edge.
                let effective_required = pot_odds + fold_margin + stack_pressure * 0.045;
                let can_value_raise = can_raise
                    && equity >= raise_threshold + 0.02
                    && (equity > effective_required + 0.06 || opponents > 2)
                    && rng.gen_bool(0.7);
                if can_value_raise {
                    let frac = if short_stack { 1.0 } else { 0.75 };
                    if let Some(t) = make_raise(frac, &mut rng) {
                        return Ok(("raise".to_string(), Some(t)));
                    }
                }
                if equity >= effective_required + aggressive_bonus
                    || (to_call <= engine.big_blind / 2 && equity > pot_odds * 0.8)
                {
                    if short_stack && can_raise && equity > pot_odds + 0.16 && rng.gen_bool(0.55) {
                        if let Some(t) = make_raise(1.0, &mut rng) {
                            return Ok(("raise".to_string(), Some(t)));
                        }
                    }
                    Ok(("call".to_string(), None))
                } else {
                    Ok(("fold".to_string(), None))
                }
            }
        }
    }
}

pub fn poker_bot_fallback(engine: &PokerEngine, bot_id: &str) -> (String, Option<u64>) {
    if let Ok(idx) = engine.player_index(bot_id) {
        let p = &engine.players[idx];
        let to_call = engine.current_bet.saturating_sub(p.current_bet);
        if to_call == 0 {
            ("check".to_string(), None)
        } else {
            ("fold".to_string(), None)
        }
    } else {
        ("fold".to_string(), None)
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

fn choose_raise_target(
    engine: &PokerEngine,
    idx: usize,
    fraction: f32,
    rng: &mut rand::rngs::ThreadRng,
) -> Option<u64> {
    let (min_to, max_to) = engine.legal_raise_bounds(idx);
    if min_to == 0 || max_to < min_to || engine.players[idx].stack == 0 {
        return None;
    }
    let p = &engine.players[idx];
    let pot: u64 = engine.players.iter().map(|x| x.total_contribution).sum();
    let to_call = engine.current_bet.saturating_sub(p.current_bet);
    let pot_after_call = pot.saturating_add(to_call);
    let mut raise_by = ((pot_after_call as f64 * fraction as f64) as u64).max(engine.min_raise);
    let unit = engine.small_blind.max(1);
    raise_by = ((raise_by + unit / 2) / unit).max(1) * unit;
    // A little human unpredictability without violating minimum bounds.
    let wiggle = unit.saturating_mul(rng.gen_range(0..=1));
    raise_by = raise_by.saturating_add(wiggle);
    let target = engine
        .current_bet
        .saturating_add(raise_by)
        .clamp(min_to, max_to);
    if target <= engine.current_bet {
        None
    } else {
        Some(target)
    }
}

fn rough_strength(hole: &[Card], community: &[Card]) -> f32 {
    if hole.len() < 2 {
        return 0.2;
    }
    if community.len() >= 3 {
        let Some(value) = best_hand(hole, community) else {
            return 0.2;
        };
        return category_strength(&value);
    }
    let a = hole[0].rank as f32;
    let b = hole[1].rank as f32;
    let high = a.max(b);
    let low = a.min(b);
    let mut score = (high - 2.0) / 12.0 * 0.42 + (low - 2.0) / 12.0 * 0.22;
    if a == b {
        score += 0.22 + (high - 2.0) / 12.0 * 0.18;
    }
    if hole[0].suit == hole[1].suit {
        score += 0.07;
    }
    if (high - low).abs() <= 2.0 {
        score += 0.06;
    }
    if high == 14.0 && low >= 10.0 {
        score += 0.08;
    }
    score.clamp(0.12, 0.95)
}

fn category_strength(value: &HandValue) -> f32 {
    let base = match value.category {
        8 => 1.0,
        7 => 0.94,
        6 => 0.86,
        5 => 0.73,
        4 => 0.64,
        3 => 0.52,
        2 => 0.38,
        1 => 0.23,
        _ => 0.08,
    };
    let kicker = value.tie.first().copied().unwrap_or(2) as f32 / 14.0;
    (base + kicker * 0.05).min(0.99)
}

fn estimate_equity(hole: &[Card], community: &[Card], opponents: usize, iterations: usize) -> f32 {
    if iterations == 0 || hole.len() < 2 {
        return 0.2;
    }
    let known: HashSet<(Suit, u8)> = hole
        .iter()
        .chain(community.iter())
        .map(|c| (c.suit, c.rank))
        .collect();
    let remaining_base: Vec<Card> = ALL_SUITS
        .iter()
        .flat_map(|&s| (2..=14).map(move |r| Card::normal(s, r)))
        .filter(|c| !known.contains(&(c.suit, c.rank)))
        .collect();

    let mut rng = rand::thread_rng();
    let mut score = 0.0f32;
    let mut deck = remaining_base.clone();
    let need_board = 5usize.saturating_sub(community.len());
    for _ in 0..iterations {
        // Partial Fisher-Yates: avoid shuffling the whole deck every time.
        let need = need_board + opponents * 2;
        for i in 0..need {
            let j = rng.gen_range(i..deck.len());
            deck.swap(i, j);
        }
        let mut board = Vec::with_capacity(5);
        board.extend_from_slice(community);
        board.extend(deck[0..need_board].iter().cloned());
        let Some(hero) = best_hand(hole, &board) else {
            continue;
        };
        let mut beaten = false;
        let mut ties = 0u32;
        let mut offset = need_board;
        for _ in 0..opponents {
            let opp = [deck[offset].clone(), deck[offset + 1].clone()];
            offset += 2;
            let Some(opp_value) = best_hand(&opp, &board) else {
                continue;
            };
            if opp_value > hero {
                beaten = true;
                break;
            }
            if opp_value == hero {
                ties += 1;
            }
        }
        if !beaten {
            score += 1.0 / (ties as f32 + 1.0);
        }
    }
    score / iterations as f32
}

/// Public helper used in diagnostics/tests: a human-readable name for a hand.
pub fn describe_hand(hole: &[Card], community: &[Card]) -> Option<&'static str> {
    best_hand(hole, community).map(|v| hand_category_name(v.category))
}
