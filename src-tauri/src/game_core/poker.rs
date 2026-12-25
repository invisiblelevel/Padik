use std::collections::{BTreeMap, HashSet};

use rand::Rng;

use crate::net::protocol::{
    BanterLine, Card, FeedEntry, FeedKind, GameMode, GameSnapshot, PlayerPublic, PokerPublic,
    PokerRules, RevealedHand, RoomConfig, Suit,
};

use super::deck::build_poker_deck;

pub const STREET_PREFLOP: &str = "preflop";
pub const STREET_FLOP: &str = "flop";
pub const STREET_TURN: &str = "turn";
pub const STREET_RIVER: &str = "river";
pub const STREET_SHOWDOWN: &str = "showdown";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct HandValue {
    pub category: u8,
    pub tie: Vec<u8>,
}

pub fn hand_category_name(category: u8) -> &'static str {
    match category {
        8 => "стрит-флеш",
        7 => "каре",
        6 => "фулл-хаус",
        5 => "флеш",
        4 => "стрит",
        3 => "тройка",
        2 => "две пары",
        1 => "пара",
        _ => "старшая карта",
    }
}

pub fn hand_category_name_en(category: u8) -> &'static str {
    match category {
        8 => "straight flush",
        7 => "four of a kind",
        6 => "full house",
        5 => "flush",
        4 => "straight",
        3 => "three of a kind",
        2 => "two pair",
        1 => "pair",
        _ => "high card",
    }
}

pub fn evaluate_five(cards: &[Card]) -> HandValue {
    debug_assert_eq!(cards.len(), 5);
    let mut ranks: Vec<u8> = cards.iter().map(|c| c.rank).collect();
    ranks.sort_unstable_by(|a, b| b.cmp(a));
    let flush = cards.iter().all(|c| c.suit == cards[0].suit);

    let mut unique = ranks.clone();
    unique.dedup();
    let straight_high = if unique.len() == 5 {
        if unique == vec![14, 5, 4, 3, 2] {
            Some(5)
        } else if unique.windows(2).all(|w| w[0] == w[1] + 1) {
            Some(unique[0])
        } else {
            None
        }
    } else {
        None
    };

    let mut counts: BTreeMap<u8, u8> = BTreeMap::new();
    for &r in &ranks {
        *counts.entry(r).or_insert(0) += 1;
    }
    let mut groups: Vec<(u8, u8)> = counts.into_iter().collect(); // (rank, count)
    groups.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));

    if flush && straight_high.is_some() {
        return HandValue {
            category: 8,
            tie: vec![straight_high.unwrap()],
        };
    }
    if groups[0].1 == 4 {
        let quad = groups[0].0;
        let kicker = groups[1].0;
        return HandValue {
            category: 7,
            tie: vec![quad, kicker],
        };
    }
    if groups[0].1 == 3 && groups.get(1).map(|g| g.1) == Some(2) {
        return HandValue {
            category: 6,
            tie: vec![groups[0].0, groups[1].0],
        };
    }
    if flush {
        return HandValue {
            category: 5,
            tie: ranks,
        };
    }
    if let Some(high) = straight_high {
        return HandValue {
            category: 4,
            tie: vec![high],
        };
    }
    if groups[0].1 == 3 {
        let trip = groups[0].0;
        let mut kickers: Vec<u8> = groups
            .iter()
            .filter(|g| g.1 == 1)
            .map(|g| g.0)
            .collect();
        kickers.sort_unstable_by(|a, b| b.cmp(a));
        let mut tie = vec![trip];
        tie.extend(kickers.into_iter().take(2));
        return HandValue { category: 3, tie };
    }
    let pairs: Vec<u8> = groups
        .iter()
        .filter(|g| g.1 == 2)
        .map(|g| g.0)
        .collect();
    if pairs.len() == 2 {
        let kicker = groups.iter().find(|g| g.1 == 1).map(|g| g.0).unwrap_or(0);
        return HandValue {
            category: 2,
            tie: vec![pairs[0], pairs[1], kicker],
        };
    }
    if pairs.len() == 1 {
        let mut kickers: Vec<u8> = groups
            .iter()
            .filter(|g| g.1 == 1)
            .map(|g| g.0)
            .collect();
        kickers.sort_unstable_by(|a, b| b.cmp(a));
        let mut tie = vec![pairs[0]];
        tie.extend(kickers.into_iter().take(3));
        return HandValue { category: 1, tie };
    }
    HandValue {
        category: 0,
        tie: ranks,
    }
}

/// Best five-card hand from hole cards plus community cards (5..=7 cards).
pub fn best_hand(hole: &[Card], community: &[Card]) -> Option<HandValue> {
    let mut all: Vec<Card> = Vec::with_capacity(hole.len() + community.len());
    all.extend_from_slice(hole);
    all.extend_from_slice(community);
    let n = all.len();
    if n < 5 {
        return None;
    }
    let mut best: Option<HandValue> = None;
    for a in 0..n - 4 {
        for b in a + 1..n - 3 {
            for c in b + 1..n - 2 {
                for d in c + 1..n - 1 {
                    for e in d + 1..n {
                        let five = [&all[a], &all[b], &all[c], &all[d], &all[e]];
                        let v = evaluate_five(&[
                            five[0].clone(),
                            five[1].clone(),
                            five[2].clone(),
                            five[3].clone(),
                            five[4].clone(),
                        ]);
                        if best.as_ref().map(|b| v > *b).unwrap_or(true) {
                            best = Some(v);
                        }
                    }
                }
            }
        }
    }
    best
}

#[derive(Debug, Clone)]
pub struct PokerPlayer {
    pub id: String,
    pub name: String,
    pub is_bot: bool,
    pub connected: bool,
    pub hand: Vec<Card>,
    pub stack: u64,
    pub folded: bool,
    pub all_in: bool,
    pub current_bet: u64,
    pub total_contribution: u64,
    pub has_acted: bool,
    pub last_action: Option<String>,
    pub eliminated: bool,
    pub lucky: bool,
}

#[derive(Debug, Clone)]
pub struct PokerEngine {
    pub room_id: String,
    pub rules: PokerRules,
    pub luck_percent: u8,
    pub phase: String,
    pub players: Vec<PokerPlayer>,
    pub deck: Vec<Card>,
    pub community: Vec<Card>,
    pub dealer_idx: usize,
    pub small_blind_idx: usize,
    pub big_blind_idx: usize,
    pub street: String,
    pub current_bet: u64,
    pub min_raise: u64,
    pub action_idx: Option<usize>,
    pub small_blind: u64,
    pub big_blind: u64,
    pub hand_no: u32,
    pub winner_ids: Vec<String>,
    pub last_event: Option<String>,
    pub feed: Vec<FeedEntry>,
    pub feed_seq: u64,
    pub hand_result: Option<String>,
    pub hand_result_en: Option<String>,
    pub hand_winners: Vec<String>,
    pub hand_pot: u64,
    pub lucky_ids: HashSet<String>,
    pub revealed: Vec<RevealedHand>,
    pub banter: Option<BanterLine>,
}

impl PokerEngine {
    pub fn new(room_id: String, rules: PokerRules, luck_percent: u8) -> Self {
        Self {
            room_id,
            rules,
            luck_percent: luck_percent.min(15),
            phase: "lobby".to_string(),
            players: Vec::new(),
            deck: Vec::new(),
            community: Vec::new(),
            dealer_idx: 0,
            small_blind_idx: 0,
            big_blind_idx: 0,
            street: STREET_PREFLOP.to_string(),
            current_bet: 0,
            min_raise: 0,
            action_idx: None,
            small_blind: 0,
            big_blind: 0,
            hand_no: 0,
            winner_ids: Vec::new(),
            last_event: None,
            feed: Vec::new(),
            feed_seq: 0,
            hand_result: None,
            hand_result_en: None,
            hand_winners: Vec::new(),
            hand_pot: 0,
            lucky_ids: HashSet::new(),
            revealed: Vec::new(),
            banter: None,
        }
    }

    pub fn add_player(&mut self, id: String, name: String, is_bot: bool) -> Result<(), String> {
        if self.phase != "lobby" {
            return Err("Нельзя войти после старта партии".into());
        }
        if self.players.len() >= self.rules.max_players as usize {
            return Err("За столом нет свободных мест".into());
        }
        if self.players.iter().any(|p| p.id == id) {
            return Err("Игрок уже в комнате".into());
        }
        let clean = name.trim();
        let name = if clean.is_empty() {
            "Гость".to_string()
        } else {
            clean.chars().take(20).collect()
        };
        self.players.push(PokerPlayer {
            id,
            name,
            is_bot,
            connected: true,
            hand: Vec::new(),
            stack: 0,
            folded: false,
            all_in: false,
            current_bet: 0,
            total_contribution: 0,
            has_acted: false,
            last_action: None,
            eliminated: false,
            lucky: false,
        });
        Ok(())
    }

    pub fn set_connected(&mut self, id: &str, connected: bool) {
        if let Some(p) = self.players.iter_mut().find(|p| p.id == id) {
            p.connected = connected;
        }
    }

    pub fn remove_lobby_player(&mut self, id: &str) {
        if self.phase == "lobby" {
            self.players.retain(|p| p.id != id);
        }
    }

    pub fn set_banter(&mut self, line: Option<BanterLine>) {
        self.banter = line;
    }

    pub fn push_feed(&mut self, kind: FeedKind, text: impl Into<String>) {
        let text = text.into();
        self.feed_seq += 1;
        self.last_event = Some(text.clone());
        self.feed.push(FeedEntry {
            id: self.feed_seq,
            text,
            kind,
        });
        if self.feed.len() > 40 {
            let excess = self.feed.len() - 40;
            self.feed.drain(0..excess);
        }
    }

    fn roll_luck(&self) -> bool {
        if self.luck_percent == 0 {
            return false;
        }
        let mut rng = rand::thread_rng();
        rng.gen_range(0..100) < self.luck_percent as u32
    }

    pub fn start_game(&mut self) -> Result<(), String> {
        if self.players.len() < 2 {
            return Err("Нужно минимум 2 игрока".into());
        }
        self.feed.clear();
        self.last_event = None;
        self.banter = None;
        self.feed_seq += 1;
        self.winner_ids.clear();
        self.hand_no = 0;
        self.lucky_ids.clear();
        self.hand_result = None;
        self.hand_result_en = None;
        self.hand_winners.clear();
        self.hand_pot = 0;
        for p in &mut self.players {
            p.stack = self.rules.starting_stack;
            p.hand.clear();
            p.folded = false;
            p.all_in = false;
            p.current_bet = 0;
            p.total_contribution = 0;
            p.has_acted = false;
            p.last_action = None;
            p.eliminated = false;
            p.lucky = false;
        }
        let first_dealer = rand::thread_rng().gen_range(0..self.players.len());
        self.dealer_idx = first_dealer;
        self.begin_new_hand(false)
    }

    pub fn next_hand(&mut self) -> Result<(), String> {
        if self.phase != "hand_over" {
            return Err("Следующая раздача сейчас недоступна".into());
        }
        self.begin_new_hand(true)
    }

    fn begin_new_hand(&mut self, rotate_dealer: bool) -> Result<(), String> {
        let active: Vec<usize> = (0..self.players.len())
            .filter(|&i| self.players[i].stack > 0)
            .collect();
        if active.len() < 2 {
            self.finish_tournament();
            return Ok(());
        }
        if rotate_dealer {
            self.dealer_idx = self.next_stack_positive(self.dealer_idx);
        }
        if self.players[self.dealer_idx].stack == 0 {
            self.dealer_idx = self.next_stack_positive(self.dealer_idx);
        }
        self.phase = "playing".to_string();
        self.hand_no += 1;
        let level = ((self.hand_no.saturating_sub(1)) / self.rules.blind_increase_every.max(1))
            .min(16);
        let factor = 1u64.checked_shl(level).unwrap_or(u64::MAX);
        self.small_blind = self
            .rules
            .small_blind
            .saturating_mul(factor)
            .min(self.rules.starting_stack.max(self.rules.small_blind));
        self.big_blind = self.small_blind.saturating_mul(2);

        for p in &mut self.players {
            p.hand.clear();
            p.folded = p.stack == 0;
            p.all_in = false;
            p.current_bet = 0;
            p.total_contribution = 0;
            p.has_acted = false;
            p.last_action = None;
            p.eliminated = p.stack == 0;
            p.lucky = false;
        }
        self.community.clear();
        self.revealed.clear();
        self.hand_result = None;
        self.hand_result_en = None;
        self.hand_winners.clear();
        self.hand_pot = 0;
        self.lucky_ids.clear();
        self.deck = build_poker_deck();
        self.current_bet = 0;
        self.min_raise = self.big_blind.max(1);
        self.action_idx = None;
        self.street = STREET_PREFLOP.to_string();

        let active_count = self.players.iter().filter(|p| p.stack > 0).count();
        if active_count == 2 {
            self.small_blind_idx = self.dealer_idx;
            self.big_blind_idx = self.next_stack_positive(self.dealer_idx);
        } else {
            self.small_blind_idx = self.next_stack_positive(self.dealer_idx);
            self.big_blind_idx = self.next_stack_positive(self.small_blind_idx);
        }

        // Two cards to each active player, starting left of the button.
        let mut deal_idx = self.dealer_idx;
        for _round in 0..2 {
            for _ in 0..active_count {
                deal_idx = self.next_stack_positive(deal_idx);
                if let Some(card) = self.deck.pop() {
                    self.players[deal_idx].hand.push(card);
                }
            }
        }

        let order = self.order_from(self.dealer_idx);
        // "Фарт": a lucky player may improve their weakest hole card before
        // betting starts. It never makes a hand worse and applies to bots too.
        for idx in order {
            if self.roll_luck() {
                self.players[idx].lucky = true;
                self.lucky_ids.insert(self.players[idx].id.clone());
                let name = self.players[idx].name.clone();
                self.apply_lucky_swap(idx);
                self.push_feed(
                    FeedKind::Luck,
                    format!("Фарт! {name} тянет замену худшей карты в закрытую."),
                );
            }
        }

        self.post_blind(self.small_blind_idx, self.small_blind);
        self.post_blind(self.big_blind_idx, self.big_blind);
        self.current_bet = self
            .players
            .iter()
            .map(|p| p.current_bet)
            .max()
            .unwrap_or(0);
        self.min_raise = self.big_blind.max(1);

        let level_small = self.small_blind;
        let level_big = self.big_blind;
        self.push_feed(
            FeedKind::Info,
            format!(
                "Раздача #{}. Блайнды {level_small}/{level_big}.",
                self.hand_no
            ),
        );

        self.action_idx = self.find_next_action(self.big_blind_idx);
        if self.action_idx.is_none() {
            // Everyone is all-in from the blinds: run the board.
            self.settle_round();
        }
        Ok(())
    }

    fn apply_lucky_swap(&mut self, idx: usize) {
        if self.players[idx].hand.len() != 2 || self.deck.is_empty() {
            return;
        }
        // Never break a pocket pair: it is usually stronger than one random
        // replacement card.
        if self.players[idx].hand[0].rank == self.players[idx].hand[1].rank {
            return;
        }
        let weak_pos = if card_key(&self.players[idx].hand[0]) <= card_key(&self.players[idx].hand[1]) {
            0
        } else {
            1
        };
        let new_card = match self.deck.pop() {
            Some(c) => c,
            None => return,
        };
        let old_card = self.players[idx].hand[weak_pos].clone();
        if card_key(&new_card) > card_key(&old_card) {
            self.players[idx].hand[weak_pos] = new_card;
            self.deck.insert(0, old_card);
        } else {
            self.deck.insert(0, new_card);
        }
    }

    fn card_lookup_sort(cards: &mut Vec<Card>) {
        cards.sort_by(|a, b| card_key(b).cmp(&card_key(a)));
    }

    fn post_blind(&mut self, idx: usize, amount: u64) {
        let stack = self.players[idx].stack;
        let pay = amount.min(stack);
        self.players[idx].stack = stack - pay;
        self.players[idx].current_bet = pay;
        self.players[idx].total_contribution += pay;
        if self.players[idx].stack == 0 {
            self.players[idx].all_in = true;
        }
        let is_sb = idx == self.small_blind_idx;
        self.players[idx].last_action = Some(if is_sb {
            format!("малый блайнд {pay}")
        } else {
            format!("большой блайнд {pay}")
        });
        self.players[idx].has_acted = false;
    }

    fn next_stack_positive(&self, from: usize) -> usize {
        let n = self.players.len();
        if n == 0 {
            return 0;
        }
        for step in 1..=n {
            let idx = (from + step) % n;
            if self.players[idx].stack > 0 {
                return idx;
            }
        }
        from
    }

    fn order_from(&self, from: usize) -> Vec<usize> {
        let n = self.players.len();
        let mut out = Vec::new();
        for step in 1..=n {
            let idx = (from + step) % n;
            if self.players[idx].stack > 0 {
                out.push(idx);
            }
        }
        out
    }

    fn find_next_action(&self, from_idx: usize) -> Option<usize> {
        let n = self.players.len();
        for step in 1..=n {
            let idx = (from_idx + step) % n;
            let p = &self.players[idx];
            if p.stack > 0
                && !p.folded
                && !p.all_in
                && (!p.has_acted || p.current_bet < self.current_bet)
            {
                return Some(idx);
            }
        }
        None
    }

    fn non_folded_count(&self) -> usize {
        self.players.iter().filter(|p| !p.folded).count()
    }

    pub fn current_actor_id(&self) -> Option<String> {
        if self.phase != "playing" {
            return None;
        }
        self.action_idx
            .and_then(|i| self.players.get(i).map(|p| p.id.clone()))
    }

    pub fn legal_raise_bounds(&self, actor_idx: usize) -> (u64, u64) {
        let p = &self.players[actor_idx];
        let max_to = p.current_bet.saturating_add(p.stack);
        if max_to <= self.current_bet || p.stack == 0 {
            return (0, 0);
        }
        let normal_min = self.current_bet.saturating_add(self.min_raise);
        let min_to = normal_min.min(max_to).max(self.current_bet + 1);
        (min_to, max_to)
    }

    pub fn poker_action(
        &mut self,
        actor_id: &str,
        action: &str,
        amount: Option<u64>,
    ) -> Result<(), String> {
        if self.phase != "playing" {
            return Err("Раздача сейчас не идёт".into());
        }
        if self.street == STREET_SHOWDOWN {
            return Err("Раздача уже закончена".into());
        }
        let idx = self.player_index(actor_id)?;
        if self.action_idx != Some(idx) {
            return Err("Сейчас ходит другой игрок".into());
        }
        let act = action.trim().to_lowercase();
        let name = self.players[idx].name.clone();

        match act.as_str() {
            "fold" => {
                self.players[idx].folded = true;
                self.players[idx].has_acted = true;
                self.players[idx].last_action = Some("Фолд".to_string());
                self.push_feed(FeedKind::Action, format!("{name}: фолд"));
                if self.non_folded_count() <= 1 {
                    if let Some(w) = self.players.iter().position(|p| !p.folded) {
                        self.award_fold_win(w);
                    }
                } else {
                    self.advance_after_action(idx);
                }
            }
            "check" => {
                let to_call = self.current_bet.saturating_sub(self.players[idx].current_bet);
                if to_call > 0 {
                    return Err("Ставка не уравнена — нужно коллировать или пасовать".into());
                }
                self.players[idx].has_acted = true;
                self.players[idx].last_action = Some("Чек".to_string());
                self.push_feed(FeedKind::Action, format!("{name}: чек"));
                self.advance_after_action(idx);
            }
            "call" => {
                let to_call = self.current_bet.saturating_sub(self.players[idx].current_bet);
                if to_call == 0 {
                    return Err("Ставки уже равны — сыграй чек".into());
                }
                let stack = self.players[idx].stack;
                let pay = to_call.min(stack);
                self.players[idx].stack -= pay;
                self.players[idx].current_bet += pay;
                self.players[idx].total_contribution += pay;
                if self.players[idx].stack == 0 {
                    self.players[idx].all_in = true;
                }
                self.players[idx].has_acted = true;
                let label = if self.players[idx].all_in {
                    format!("Колл — олл-ин {pay}")
                } else {
                    format!("Колл {pay}")
                };
                self.players[idx].last_action = Some(label.clone());
                self.push_feed(FeedKind::Action, format!("{name}: {}", label.to_lowercase()));
                self.advance_after_action(idx);
            }
            "raise" => {
                let target = amount.ok_or("Укажи сумму, до которой поднимаешь ставку")?;
                let p_bet = self.players[idx].current_bet;
                let stack = self.players[idx].stack;
                if stack == 0 {
                    return Err("У тебя не осталось фишек".into());
                }
                let max_to = p_bet.saturating_add(stack);
                let (min_to, _) = self.legal_raise_bounds(idx);
                let all_in_target = target == max_to;
                if target <= self.current_bet {
                    return Err("Рейз должен быть больше текущей ставки".into());
                }
                if target > max_to {
                    return Err("Недостаточно фишек для такого рейза".into());
                }
                if target < min_to && !all_in_target {
                    return Err(format!("Минимальный рейз — до {min_to}"));
                }
                let pay = target - p_bet;
                let old_current = self.current_bet;
                let old_min_raise = self.min_raise;
                let raise_inc = target - old_current;
                let full_raise = raise_inc >= old_min_raise;

                self.players[idx].stack -= pay;
                self.players[idx].current_bet = target;
                self.players[idx].total_contribution += pay;
                if self.players[idx].stack == 0 {
                    self.players[idx].all_in = true;
                }
                self.current_bet = target;
                if full_raise {
                    self.min_raise = raise_inc.max(1);
                }
                if full_raise {
                    for j in 0..self.players.len() {
                        if j != idx && !self.players[j].folded && !self.players[j].all_in {
                            self.players[j].has_acted = false;
                        }
                    }
                }
                self.players[idx].has_acted = true;
                let label = if self.players[idx].all_in {
                    format!("Олл-ин до {target}")
                } else {
                    format!("Рейз до {target}")
                };
                self.players[idx].last_action = Some(label.clone());
                self.push_feed(FeedKind::Action, format!("{name}: {}", label.to_lowercase()));
                self.advance_after_action(idx);
            }
            _ => return Err("Неизвестное действие (доступны fold, check, call, raise)".into()),
        }
        Ok(())
    }

    fn advance_after_action(&mut self, actor_idx: usize) {
        self.action_idx = None;
        if self.non_folded_count() <= 1 {
            if let Some(w) = self.players.iter().position(|p| !p.folded) {
                self.award_fold_win(w);
            }
            return;
        }
        match self.find_next_action(actor_idx) {
            Some(next) => self.action_idx = Some(next),
            None => self.settle_round(),
        }
    }

    fn settle_round(&mut self) {
        loop {
            for p in &mut self.players {
                p.current_bet = 0;
                p.has_acted = false;
            }
            self.current_bet = 0;
            self.min_raise = self.big_blind.max(1);
            self.action_idx = None;

            if self.street == STREET_RIVER || self.street == STREET_SHOWDOWN {
                self.showdown();
                return;
            }
            if self.deck.is_empty() {
                self.showdown();
                return;
            }
            // Burn one, then deal the next street.
            self.deck.pop();
            match self.street.as_str() {
                STREET_PREFLOP => {
                    for _ in 0..3 {
                        if let Some(c) = self.deck.pop() {
                            self.community.push(c);
                        }
                    }
                    self.street = STREET_FLOP.to_string();
                }
                STREET_FLOP => {
                    if let Some(c) = self.deck.pop() {
                        self.community.push(c);
                    }
                    self.street = STREET_TURN.to_string();
                }
                STREET_TURN => {
                    if let Some(c) = self.deck.pop() {
                        self.community.push(c);
                    }
                    self.street = STREET_RIVER.to_string();
                }
                _ => {
                    self.showdown();
                    return;
                }
            }
            if let Some(next) = self.find_next_action(self.dealer_idx) {
                self.action_idx = Some(next);
                return;
            }
            // No one can bet anymore (everyone is all-in): keep running out.
        }
    }

    fn award_fold_win(&mut self, winner_idx: usize) {
        let pot: u64 = self.players.iter().map(|p| p.total_contribution).sum();
        self.players[winner_idx].stack += pot;
        let name = self.players[winner_idx].name.clone();
        let winner_id = self.players[winner_idx].id.clone();
        self.hand_pot = pot;
        self.hand_winners = vec![winner_id];
        let text = format!("{name} забирает банк {pot} — все спасовали.");
        let text_en = format!("{name} takes the pot of {pot} — everyone else folded.");
        self.hand_result = Some(text.clone());
        self.hand_result_en = Some(text_en);
        self.revealed.clear();
        self.action_idx = None;
        self.push_feed(FeedKind::Win, text);
        self.finish_hand();
    }

    fn showdown(&mut self) {
        self.action_idx = None;
        self.street = STREET_SHOWDOWN.to_string();
        let live: Vec<usize> = self
            .players
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.folded)
            .map(|(i, _)| i)
            .collect();
        if live.is_empty() {
            return;
        }
        if live.len() == 1 {
            self.award_fold_win(live[0]);
            return;
        }

        let mut values: Vec<Option<HandValue>> = vec![None; self.players.len()];
        for &idx in &live {
            values[idx] = best_hand(&self.players[idx].hand, &self.community);
        }
        self.revealed = live
            .iter()
            .map(|&idx| {
                let mut cards = self.players[idx].hand.clone();
                Self::card_lookup_sort(&mut cards);
                RevealedHand {
                    player_id: self.players[idx].id.clone(),
                    cards,
                }
            })
            .collect();

        let total_pot: u64 = self.players.iter().map(|p| p.total_contribution).sum();
        self.hand_pot = total_pot;

        let mut levels: Vec<u64> = self
            .players
            .iter()
            .map(|p| p.total_contribution)
            .filter(|&c| c > 0)
            .collect();
        levels.sort_unstable();
        levels.dedup();

        let n = self.players.len();
        let start_after_dealer = (self.dealer_idx + 1) % n;
        let mut awards: BTreeMap<usize, u64> = BTreeMap::new();
        let mut prev = 0u64;
        let mut messages: Vec<String> = Vec::new();
        let mut messages_en: Vec<String> = Vec::new();

        for level in levels {
            let mut pot = 0u64;
            for p in &self.players {
                let upper = p.total_contribution.min(level);
                let lower = p.total_contribution.min(prev);
                pot += upper.saturating_sub(lower);
            }
            let eligible: Vec<usize> = live
                .iter()
                .copied()
                .filter(|&i| self.players[i].total_contribution >= level)
                .collect();
            if pot == 0 || eligible.is_empty() {
                prev = level;
                continue;
            }
            let best = eligible
                .iter()
                .filter_map(|&i| values[i].clone())
                .max()
                .unwrap();
            let mut winners: Vec<usize> = eligible
                .iter()
                .copied()
                .filter(|&i| values[i].as_ref() == Some(&best))
                .collect();
            winners.sort_by_key(|&i| (i + n - start_after_dealer) % n);
            let split = pot / winners.len() as u64;
            let remainder = pot % winners.len() as u64;
            for (pos, &w) in winners.iter().enumerate() {
                let award = split + if (pos as u64) < remainder { 1 } else { 0 };
                *awards.entry(w).or_insert(0) += award;
            }
            let category = hand_category_name(best.category);
            let category_en = hand_category_name_en(best.category);
            if winners.len() == 1 {
                let w = winners[0];
                messages.push(format!(
                    "{} забирает {pot} — {category}.",
                    self.players[w].name
                ));
                messages_en.push(format!(
                    "{} takes {pot} — {category_en}.",
                    self.players[w].name
                ));
            } else {
                let names: Vec<String> = winners
                    .iter()
                    .map(|&w| self.players[w].name.clone())
                    .collect();
                messages.push(format!(
                    "Банк {pot} делится: {} — {category}.",
                    names.join(", ")
                ));
                messages_en.push(format!(
                    "Pot {pot} is split: {} — {category_en}.",
                    names.join(", ")
                ));
            }
            prev = level;
        }

        for (idx, award) in &awards {
            self.players[*idx].stack += *award;
        }
        self.hand_winners = awards.keys().map(|&i| self.players[i].id.clone()).collect();
        // One winner taking every pot (including side pots) should read as a
        // single sentence rather than a repeated "X забирает ..." list.
        self.hand_result = if awards.len() == 1 {
            awards
                .iter()
                .next()
                .map(|(&idx, &total)| {
                    let category = values[idx]
                        .as_ref()
                        .map(|v| hand_category_name(v.category))
                        .unwrap_or("старшая карта");
                    format!("{} забирает {total} — {category}.", self.players[idx].name)
                })
        } else {
            Some(messages.join(" "))
        };
        self.hand_result_en = if awards.len() == 1 {
            awards
                .iter()
                .next()
                .map(|(&idx, &total)| {
                    let category = values[idx]
                        .as_ref()
                        .map(|v| hand_category_name_en(v.category))
                        .unwrap_or("high card");
                    format!("{} takes {total} — {category}.", self.players[idx].name)
                })
        } else {
            Some(messages_en.join(" "))
        };
        for m in messages {
            self.push_feed(FeedKind::Win, m);
        }
        self.finish_hand();
    }

    fn finish_tournament(&mut self) {
        self.phase = "finished".to_string();
        self.action_idx = None;
        let best = self
            .players
            .iter()
            .enumerate()
            .max_by_key(|(_, p)| p.stack)
            .map(|(i, _)| i);
        self.winner_ids.clear();
        if let Some(idx) = best {
            let name = self.players[idx].name.clone();
            self.winner_ids.push(self.players[idx].id.clone());
            self.hand_result = Some(format!("{name} забирает всё. Стол за ним!"));
            self.hand_result_en = Some(format!("{name} takes it all. The table is theirs!"));
            self.push_feed(FeedKind::Win, format!("{name} выигрывает стол!"));
        }
    }

    fn finish_hand(&mut self) {
        self.action_idx = None;
        let with_chips = self.players.iter().filter(|p| p.stack > 0).count();
        if with_chips <= 1 {
            self.finish_tournament();
        } else {
            self.phase = "hand_over".to_string();
        }
    }

    pub fn player_index(&self, id: &str) -> Result<usize, String> {
        self.players
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| "Игрок не найден".into())
    }

    pub fn snapshot_for(&self, viewer_id: &str) -> GameSnapshot {
        let is_lobby = self.phase == "lobby";
        let my_hand = self
            .players
            .iter()
            .find(|p| p.id == viewer_id)
            .map(|p| p.hand.clone())
            .unwrap_or_default();
        let viewer_idx = self.players.iter().position(|p| p.id == viewer_id);

        let players_public = self
            .players
            .iter()
            .enumerate()
            .map(|(i, p)| PlayerPublic {
                id: p.id.clone(),
                name: p.name.clone(),
                is_bot: p.is_bot,
                connected: p.connected,
                card_count: p.hand.len(),
                stack: Some(p.stack),
                current_bet: p.current_bet,
                folded: p.folded,
                all_in: p.all_in,
                is_dealer: !is_lobby && i == self.dealer_idx,
                is_small_blind: !is_lobby && i == self.small_blind_idx,
                is_big_blind: !is_lobby && i == self.big_blind_idx,
                last_action: p.last_action.clone(),
                eliminated: p.eliminated,
            })
            .collect();

        let poker = if is_lobby {
            None
        } else {
            let pot: u64 = self.players.iter().map(|p| p.total_contribution).sum();
            let acting = self
                .action_idx
                .zip(viewer_idx)
                .filter(|(a, v)| a == v)
                .map(|(a, _)| a);
            let (to_call, can_check, min_raise_to, max_raise_to) = if let Some(idx) = acting {
                let p = &self.players[idx];
                let to_call = self.current_bet.saturating_sub(p.current_bet);
                let (min_to, max_to) = self.legal_raise_bounds(idx);
                (to_call, to_call == 0, min_to, max_to)
            } else {
                (0, false, 0, 0)
            };
            Some(PokerPublic {
                street: self.street.clone(),
                community: self.community.clone(),
                pot,
                current_bet: self.current_bet,
                min_raise: self.min_raise,
                dealer_id: self.players.get(self.dealer_idx).map(|p| p.id.clone()),
                small_blind: self.small_blind,
                big_blind: self.big_blind,
                hand_no: self.hand_no,
                to_call,
                can_check,
                min_raise_to,
                max_raise_to,
                hand_result: self.hand_result.clone(),
                hand_result_en: self.hand_result_en.clone(),
                hand_winners: self.hand_winners.clone(),
                hand_pot: self.hand_pot,
            })
        };

        let turn_id = if self.phase == "playing" {
            self.action_idx
                .and_then(|i| self.players.get(i).map(|p| p.id.clone()))
        } else {
            None
        };
        let mut lucky_ids: Vec<String> = self.lucky_ids.iter().cloned().collect();
        lucky_ids.sort();

        GameSnapshot {
            room_id: self.room_id.clone(),
            mode: GameMode::Poker,
            phase: self.phase.clone(),
            viewer_id: viewer_id.to_string(),
            config: RoomConfig {
                luck_percent: self.luck_percent,
                durak_rules: None,
                poker_rules: Some(self.rules.clone()),
            },
            trump: None,
            trump_card: None,
            deck_count: self.deck.len(),
            attacker_id: None,
            defender_id: None,
            turn_id,
            passed_ids: Vec::new(),
            table_pairs: Vec::new(),
            players: players_public,
            my_hand,
            winner_ids: self.winner_ids.clone(),
            loser_id: None,
            last_event: self.last_event.clone(),
            feed: self.feed.clone(),
            poker,
            revealed_hands: self.revealed.clone(),
            lucky_ids,
            banter: self.banter.clone(),
            pagon_by: Vec::new(),
            max_attack_slots: 0,
        }
    }
}

fn card_key(card: &Card) -> u16 {
    let suit = match card.suit {
        Suit::Clubs => 0,
        Suit::Diamonds => 1,
        Suit::Hearts => 2,
        Suit::Spades => 3,
    };
    card.rank as u16 * 4 + suit
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_core::poker_ai::decide_poker_action;
    use crate::net::protocol::{BotConfig, BotDifficulty};

    fn card(code: &str) -> Card {
        let (rank_part, suit_part) = code.split_at(code.len() - 1);
        let rank = match rank_part {
            "J" => 11,
            "Q" => 12,
            "K" => 13,
            "A" => 14,
            other => other.parse::<u8>().expect("rank"),
        };
        let suit = match suit_part.to_ascii_lowercase().as_str() {
            "c" => Suit::Clubs,
            "d" => Suit::Diamonds,
            "h" => Suit::Hearts,
            "s" => Suit::Spades,
            _ => panic!("suit"),
        };
        Card::normal(suit, rank)
    }

    fn hand(codes: &[&str]) -> Vec<Card> {
        codes.iter().map(|c| card(c)).collect()
    }

    fn config() -> RoomConfig {
        RoomConfig {
            luck_percent: 7,
            durak_rules: None,
            poker_rules: Some(PokerRules {
                starting_stack: 1000,
                small_blind: 10,
                max_players: 6,
                blind_increase_every: 8,
            }),
        }
    }

    fn started(players: usize, luck: u8) -> PokerEngine {
        let cfg = config();
        let mut e = PokerEngine::new("TEST".into(), cfg.poker(), luck);
        e.luck_percent = luck;
        for i in 0..players {
            e.add_player(format!("p{i}"), format!("Игрок {i}"), false).unwrap();
        }
        e.start_game().unwrap();
        e
    }

    fn value(codes: &[&str]) -> HandValue {
        evaluate_five(&hand(codes))
    }

    #[test]
    fn five_card_evaluator_orders_all_categories() {
        let royal = value(&["As", "Ks", "Qs", "Js", "10s"]);
        assert_eq!(royal.category, 8);
        let quads = value(&["7c", "7d", "7h", "7s", "2c"]);
        assert_eq!(quads.category, 7);
        let full = value(&["Kc", "Kd", "Kh", "2c", "2d"]);
        assert_eq!(full.category, 6);
        assert_eq!(full.tie, vec![13, 2]);
        let flush = value(&["Ah", "Jh", "8h", "4h", "2h"]);
        assert_eq!(flush.category, 5);
        let straight = value(&["9c", "8d", "7h", "6s", "5c"]);
        assert_eq!(straight.category, 4);
        assert_eq!(straight.tie, vec![9]);
        let wheel = value(&["As", "2c", "3d", "4h", "5s"]);
        assert_eq!(wheel.category, 4);
        assert_eq!(wheel.tie, vec![5]);
        let trips = value(&["Qc", "Qd", "Qh", "9s", "4c"]);
        assert_eq!(trips.category, 3);
        let two_pair = value(&["Ac", "Ad", "Kc", "Kd", "3h"]);
        assert_eq!(two_pair.category, 2);
        let pair = value(&["Ac", "Ad", "Kc", "Qd", "3h"]);
        assert_eq!(pair.category, 1);
        let high = value(&["Ac", "Kd", "Qh", "9s", "3c"]);
        assert_eq!(high.category, 0);
        assert!(royal > quads && quads > full && full > flush && flush > straight);
        assert!(straight > trips && trips > two_pair && two_pair > pair && pair > high);
    }

    #[test]
    fn kickers_break_ties_and_wheel_loses_to_higher_straight() {
        let two_pair_low = value(&["Ac", "Ad", "Kc", "Kd", "2h"]);
        let two_pair_high = value(&["Ac", "Ad", "Kc", "Kd", "3h"]);
        assert!(two_pair_high > two_pair_low);
        let pair_low = value(&["8c", "8d", "Ac", "Qd", "3h"]);
        let pair_high = value(&["8c", "8d", "Ac", "Jd", "3h"]);
        assert!(pair_low > pair_high);
        let wheel = value(&["As", "2c", "3d", "4h", "5s"]);
        let six_high = value(&["2c", "3d", "4h", "5s", "6c"]);
        assert!(six_high > wheel);
    }

    #[test]
    fn best_hand_picks_the_best_five_of_seven() {
        // A heart flush beats a pair of aces from the same seven cards.
        let hole = hand(&["Ah", "2h"]);
        let board = hand(&["Kh", "Qh", "7h", "3c", "Ac"]);
        let best = best_hand(&hole, &board).unwrap();
        assert_eq!(best.category, 5);
        let board_plays = best_hand(&hand(&["3d", "4d"]), &hand(&["As", "Ks", "Qs", "Js", "10s"])).unwrap();
        assert_eq!(board_plays.category, 8);
    }

    #[test]
    fn poker_deck_is_52_unique_standard_cards() {
        let deck = build_poker_deck();
        assert_eq!(deck.len(), 52);
        assert_eq!(deck.iter().map(|c| &c.id).collect::<HashSet<_>>().len(), 52);
        assert!(deck.iter().all(|c| c.rank >= 2 && c.rank <= 14 && !c.joker));
    }

    #[test]
    fn heads_up_blinds_action_order_and_streets() {
        let mut e = started(2, 0);
        let dealer = e.dealer_idx;
        let sb = e.small_blind_idx;
        let bb = e.big_blind_idx;
        assert_eq!(sb, dealer, "heads-up: dealer posts small blind");
        assert_ne!(bb, dealer);
        assert_eq!(e.players[sb].stack, 990);
        assert_eq!(e.players[bb].stack, 980);
        assert_eq!(e.action_idx, Some(sb), "heads-up dealer acts first preflop");
        assert_eq!(e.street, STREET_PREFLOP);
        let sb_id = e.players[sb].id.clone();
        let bb_id = e.players[bb].id.clone();

        e.poker_action(&sb_id, "call", None).unwrap();
        assert_eq!(e.action_idx, Some(bb), "big blind must get their option");
        e.poker_action(&bb_id, "check", None).unwrap();
        assert_eq!(e.street, STREET_FLOP);
        assert_eq!(e.community.len(), 3);
        assert_eq!(e.action_idx, Some(bb), "postflop first act is left of the button");
        e.poker_action(&bb_id, "check", None).unwrap();
        e.poker_action(&sb_id, "check", None).unwrap();
        assert_eq!(e.street, STREET_TURN);
        assert_eq!(e.community.len(), 4);
        e.poker_action(&bb_id, "check", None).unwrap();
        e.poker_action(&sb_id, "check", None).unwrap();
        assert_eq!(e.street, STREET_RIVER);
        assert_eq!(e.community.len(), 5);
        e.poker_action(&bb_id, "check", None).unwrap();
        e.poker_action(&sb_id, "check", None).unwrap();
        assert_eq!(e.phase, "hand_over");
        assert!(e.hand_result.is_some());
        assert_eq!(e.hand_winners.len(), 1);
        assert_eq!(e.players.iter().map(|p| p.stack).sum::<u64>(), 2000);
        assert_eq!(e.revealed.len(), 2);
        assert_eq!(e.street, STREET_SHOWDOWN);
    }

    #[test]
    fn raise_and_illegal_actions_are_validated_without_mutation() {
        let mut e = started(2, 0);
        let sb = e.small_blind_idx;
        let bb = e.big_blind_idx;
        let sb_id = e.players[sb].id.clone();
        let bb_id = e.players[bb].id.clone();
        // Out of turn and impossible actions are rejected.
        assert!(e.poker_action(&bb_id, "check", None).is_err());
        assert!(e.poker_action(&sb_id, "check", None).is_err());
        let before = e.players[sb].stack;
        assert!(e.poker_action(&sb_id, "raise", Some(30)).is_err());
        assert!(e.poker_action(&sb_id, "raise", Some(10_000)).is_err());
        assert!(e.poker_action(&sb_id, "raise", None).is_err());
        assert_eq!(e.players[sb].stack, before);
        assert_eq!(e.current_bet, 20);
        e.poker_action(&sb_id, "raise", Some(40)).unwrap();
        assert_eq!(e.current_bet, 40);
        assert_eq!(e.players[sb].current_bet, 40);
        assert_eq!(e.players[sb].stack, 960);
        assert_eq!(e.action_idx, Some(bb));
        assert!(e.poker_action(&bb_id, "check", None).is_err());
        e.poker_action(&bb_id, "call", None).unwrap();
        assert_eq!(e.street, STREET_FLOP);
        assert_eq!(e.players.iter().map(|p| p.total_contribution).sum::<u64>(), 80);
    }

    #[test]
    fn fold_awards_pot_and_next_hand_rotates_button() {
        let mut e = started(2, 0);
        let sb = e.small_blind_idx;
        let bb = e.big_blind_idx;
        let sb_id = e.players[sb].id.clone();
        let bb_id = e.players[bb].id.clone();
        let old_dealer = e.dealer_idx;
        e.poker_action(&sb_id, "fold", None).unwrap();
        assert_eq!(e.phase, "hand_over");
        assert_eq!(e.players[bb].stack, 1010, "980 left after the blind + the 30 pot");
        assert_eq!(e.players[sb].stack, 990);
        assert_eq!(e.hand_pot, 30);
        assert!(e.revealed.is_empty(), "cards are not shown after a fold");
        assert_eq!(e.hand_winners, vec![bb_id.clone()]);
        assert_eq!(e.players.iter().map(|p| p.stack).sum::<u64>(), 2000);
        let first_hand = e.hand_no;
        e.next_hand().unwrap();
        assert_eq!(e.hand_no, first_hand + 1);
        assert_eq!(e.dealer_idx, bb, "button moves to the other player");
        assert_ne!(e.dealer_idx, old_dealer);
        assert_eq!(e.small_blind_idx, bb);
        assert_eq!(e.phase, "playing");
    }

    #[test]
    fn all_in_runs_out_the_board_and_finishes_the_match() {
        for _ in 0..12 {
            let mut e = started(2, 0);
            let sb = e.small_blind_idx;
            let bb = e.big_blind_idx;
            let sb_id = e.players[sb].id.clone();
            let bb_id = e.players[bb].id.clone();
            e.poker_action(&sb_id, "raise", Some(1000)).unwrap();
            e.poker_action(&bb_id, "call", None).unwrap();
            // A split pot can leave both players with chips; otherwise the
            // match is over after this all-in.
            assert!(e.phase == "finished" || e.phase == "hand_over");
            assert_eq!(e.community.len(), 5);
            assert_eq!(e.revealed.len(), 2);
            assert_eq!(e.players.iter().map(|p| p.stack).sum::<u64>(), 2000);
            if e.phase == "finished" {
                assert_eq!(e.winner_ids.len(), 1);
                assert!(e.players.iter().any(|p| p.stack == 0));
            }
        }
    }

    #[test]
    fn side_pots_are_awarded_to_the_right_winners() {
        let mut e = PokerEngine::new("SIDE".into(), config().poker(), 0);
        for i in 0..3 {
            e.add_player(format!("p{i}"), format!("Игрок {i}"), false).unwrap();
        }
        e.phase = "playing".to_string();
        e.street = STREET_RIVER.to_string();
        e.hand_no = 1;
        e.dealer_idx = 0;
        e.small_blind_idx = 1;
        e.big_blind_idx = 2;
        let holes = [
            ["As", "Ad"],
            ["Ks", "Kd"],
            ["Qs", "Qd"],
        ];
        let contributions = [100u64, 200, 200];
        for i in 0..3 {
            e.players[i].hand = hand(&holes[i]);
            e.players[i].total_contribution = contributions[i];
            e.players[i].current_bet = 0;
            e.players[i].stack = 0;
            e.players[i].all_in = true;
            e.players[i].folded = false;
            e.players[i].has_acted = true;
        }
        e.community = hand(&["2c", "7d", "9h", "Jc", "3s"]);
        e.showdown();
        assert_eq!(e.players[0].stack, 300, "AA wins the main pot of 300");
        assert_eq!(e.players[1].stack, 200, "KK wins the side pot between B and C");
        assert_eq!(e.players[2].stack, 0);
        assert_eq!(e.players.iter().map(|p| p.stack).sum::<u64>(), 500);
        assert_eq!(e.hand_pot, 500);
        assert_eq!(e.hand_winners, vec!["p0".to_string(), "p1".to_string()]);
        assert_eq!(e.revealed.len(), 3);
        assert_eq!(e.phase, "hand_over");
    }

    #[test]
    fn folded_dead_money_is_included_in_pots() {
        let mut e = PokerEngine::new("SIDE".into(), config().poker(), 0);
        for i in 0..4 {
            e.add_player(format!("p{i}"), format!("Игрок {i}"), false).unwrap();
        }
        e.phase = "playing".to_string();
        e.street = STREET_RIVER.to_string();
        e.hand_no = 1;
        e.dealer_idx = 0;
        e.players[0].hand = hand(&["As", "Ad"]);
        e.players[1].hand = hand(&["Ks", "Kd"]);
        e.players[2].hand = hand(&["Qs", "Qd"]);
        e.players[3].hand = hand(&["2c", "3c"]);
        let contributions = [100u64, 200, 200, 50];
        for (i, c) in contributions.iter().enumerate() {
            e.players[i].total_contribution = *c;
            e.players[i].stack = 0;
            e.players[i].all_in = i != 3;
            e.players[i].folded = i == 3;
            e.players[i].has_acted = true;
        }
        e.community = hand(&["2d", "7d", "9h", "Jc", "3s"]);
        e.showdown();
        assert_eq!(e.players[0].stack, 350);
        assert_eq!(e.players[1].stack, 200);
        assert_eq!(e.players[2].stack, 0);
        assert_eq!(e.players[3].stack, 0);
        assert_eq!(e.players.iter().map(|p| p.stack).sum::<u64>(), 550);
    }

    #[test]
    fn luck_swap_applies_to_every_player_and_can_be_disabled() {
        let lucky = started(2, 100);
        assert_eq!(lucky.lucky_ids.len(), 2);
        assert!(lucky.feed.iter().any(|f| f.kind == FeedKind::Luck));
        assert_eq!(lucky.players[0].hand.len(), 2);
        let unlucky = started(2, 0);
        assert!(unlucky.lucky_ids.is_empty());
        assert!(unlucky.feed.iter().all(|f| f.kind != FeedKind::Luck));
    }

    #[test]
    fn snapshots_do_not_leak_opponent_hole_cards() {
        let e = started(3, 0);
        let p0 = e.players[0].id.clone();
        let p1 = e.players[1].id.clone();
        let p2 = e.players[2].id.clone();
        let snap0 = e.snapshot_for(&p0);
        let snap1 = e.snapshot_for(&p1);
        assert_eq!(snap0.viewer_id, p0);
        assert_eq!(snap0.my_hand, e.players[0].hand);
        assert_eq!(snap1.my_hand, e.players[1].hand);
        assert_ne!(snap0.my_hand, snap1.my_hand);
        assert!(snap0.revealed_hands.is_empty());
        let json0 = serde_json::to_string(&snap0).unwrap();
        assert!(json0.contains(&e.players[0].hand[0].id));
        for c in &e.players[1].hand {
            // The actual card ID never appears in the serialized private snapshot.
            assert!(!json0.contains(&format!("\"{}\"", c.id)), "leaked {} to p0", c.id);
        }
        for c in &e.players[2].hand {
            assert!(!json0.contains(&format!("\"{}\"", c.id)), "leaked {} to p0", c.id);
        }
        assert_eq!(snap0.players.len(), 3);
        assert!(snap0.poker.is_some());
        let _ = p2;
    }

    #[test]
    fn poker_bot_tournament_finishes_without_illegal_actions() {
        for variant in 0..3 {
            let cfg = config();
            let mut e = PokerEngine::new("BOTS".into(), cfg.poker(), 7);
            let diffs = [
                BotDifficulty::Easy,
                BotDifficulty::Medium,
                BotDifficulty::Hard,
            ];
            let mut bots = Vec::new();
            for i in 0..3 {
                e.add_player(format!("b{i}"), format!("Бот {i}"), true).unwrap();
                bots.push(BotConfig::for_difficulty(diffs[(i + variant) % 3], i == 2, None));
            }
            e.start_game().unwrap();
            let mut steps = 0usize;
            let mut hands = 0usize;
            while e.phase != "finished" && steps < 5000 && hands < 160 {
                if e.phase == "hand_over" {
                    e.next_hand().unwrap();
                    hands += 1;
                    continue;
                }
                let actor = e.current_actor_id().expect("actor during a poker hand");
                let idx = e.player_index(&actor).unwrap();
                let (action, amount) = decide_poker_action(&e, &actor, &bots[idx])
                    .unwrap_or_else(|_| ("fold".into(), None));
                let debug = format!("{action} {amount:?}");
                e.poker_action(&actor, &action, amount).unwrap_or_else(|err| {
                    panic!(
                        "variant={variant} step={steps} hand={} actor={actor} action={debug}: {err}; street={} pot={}",
                        e.hand_no, e.street, e.hand_pot
                    )
                });
                steps += 1;
            }
            assert_eq!(e.phase, "finished", "variant={variant} hands={hands} steps={steps}");
            assert_eq!(e.winner_ids.len(), 1);
            assert_eq!(e.players.iter().map(|p| p.stack).sum::<u64>(), 3000);
        }
    }
}
