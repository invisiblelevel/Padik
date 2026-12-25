use std::collections::HashSet;

use rand::Rng;

use crate::net::protocol::{
    BanterLine, Card, DurakRules, FeedEntry, FeedKind, GameMode, GameSnapshot, PlayerPublic,
    RoomConfig, Suit, TablePair,
};

use super::deck::{build_deck, card_beats};

#[derive(Debug, Clone)]
pub struct DurakPlayer {
    pub id: String,
    pub name: String,
    pub is_bot: bool,
    pub connected: bool,
    pub hand: Vec<Card>,
    pub finished: bool,
    pub lucky: bool,
    /// Rank of the last card this player put on the table. Used to recognise
    /// the yard "pagon": leaving the game with a six as the very last card.
    pub last_played_rank: Option<u8>,
}

#[derive(Debug, Clone)]
pub struct DurakEngine {
    pub room_id: String,
    pub rules: DurakRules,
    pub luck_percent: u8,
    pub phase: String,
    /// The first element is the bottom card; the last element is drawn next.
    pub deck: Vec<Card>,
    pub trump: Option<Suit>,
    pub players: Vec<DurakPlayer>,
    pub attacker_idx: usize,
    pub defender_idx: usize,
    pub turn_idx: usize,
    pub table_pairs: Vec<TablePair>,
    pub passed_ids: HashSet<String>,
    pub winner_ids: Vec<String>,
    pub loser_id: Option<String>,
    pub lucky_ids: HashSet<String>,
    pub last_event: Option<String>,
    pub feed: Vec<FeedEntry>,
    pub feed_seq: u64,
    pub banter: Option<BanterLine>,
    pub pagon_by: Vec<String>,
    /// Cards held by the current defender at the start of this bout. The
    /// number of attacks in a bout is capped by this value (and by six),
    /// not by the defender's ever-shrinking hand after each cover.
    pub bout_defender_cards: usize,
}

impl DurakEngine {
    pub fn new(room_id: String, rules: DurakRules, luck_percent: u8) -> Self {
        Self {
            room_id,
            rules,
            luck_percent: luck_percent.min(15),
            phase: "lobby".to_string(),
            deck: Vec::new(),
            trump: None,
            players: Vec::new(),
            attacker_idx: 0,
            defender_idx: 0,
            turn_idx: 0,
            table_pairs: Vec::new(),
            passed_ids: HashSet::new(),
            winner_ids: Vec::new(),
            loser_id: None,
            lucky_ids: HashSet::new(),
            last_event: None,
            feed: Vec::new(),
            feed_seq: 0,
            banter: None,
            pagon_by: Vec::new(),
            bout_defender_cards: 0,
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
        self.players.push(DurakPlayer {
            id,
            name,
            is_bot,
            connected: true,
                hand: Vec::new(),
                finished: false,
                lucky: false,
                last_played_rank: None,
        });
        Ok(())
    }

    pub fn set_connected(&mut self, id: &str, connected: bool) {
        if let Some(p) = self.players.iter_mut().find(|p| p.id == id) {
            p.connected = connected;
        }
    }

    pub fn set_banter(&mut self, line: Option<BanterLine>) {
        self.banter = line;
    }

    pub fn remove_lobby_player(&mut self, id: &str) {
        if self.phase == "lobby" {
            self.players.retain(|p| p.id != id);
        }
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
        self.deck = build_deck(self.rules.deck_size);
        self.trump = self.deck.first().map(|c| c.suit);
        self.table_pairs.clear();
        self.passed_ids.clear();
        self.winner_ids.clear();
        self.loser_id = None;
        self.lucky_ids.clear();
        self.pagon_by.clear();
        self.bout_defender_cards = 0;
        self.phase = "playing".to_string();
        self.feed_seq += 1;

        for p in &mut self.players {
            p.hand.clear();
            p.finished = false;
            p.lucky = false;
            p.last_played_rank = None;
        }

        self.deal_round(0, None);
        self.attacker_idx = self.pick_first_attacker();
        self.defender_idx = self.next_active_player(self.attacker_idx);
        self.turn_idx = self.attacker_idx;

        let trump_text = self
            .trump
            .map(|s| format!("Козырь — {}.", s.symbol()))
            .unwrap_or_default();
        self.push_feed(FeedKind::Info, format!("Раздача. {trump_text}"));

        // "Фарт": a small individual chance, rolled for humans and bots alike.
        // A lucky player receives one Joker for this deal.
        for idx in 0..self.players.len() {
            if self.roll_luck() {
                self.players[idx].lucky = true;
                self.lucky_ids.insert(self.players[idx].id.clone());
                self.players[idx].hand.push(Card::joker());
                let name = self.players[idx].name.clone();
                self.push_feed(
                    FeedKind::Luck,
                    format!("Фарт! {name} вытянул Джокера — он бьёт любую карту."),
                );
            }
        }
        Ok(())
    }

    fn pick_first_attacker(&self) -> usize {
        // Prefer the player with the lowest trump. If nobody has a trump, use
        // the lowest card; this is a common casual variant.
        let mut best_trump: Option<(u8, usize)> = None;
        for (i, p) in self.players.iter().enumerate() {
            for c in &p.hand {
                if !c.joker && self.trump == Some(c.suit) {
                    if best_trump.map(|(r, _)| c.rank < r).unwrap_or(true) {
                        best_trump = Some((c.rank, i));
                    }
                }
            }
        }
        if let Some((_, idx)) = best_trump {
            return idx;
        }
        self.players
            .iter()
            .enumerate()
            .flat_map(|(i, p)| p.hand.iter().map(move |c| (c.rank, c.suit.code(), i)))
            .min()
            .map(|(_, _, i)| i)
            .unwrap_or(0)
    }

    pub fn active_count(&self) -> usize {
        self.players.iter().filter(|p| !p.finished).count()
    }

    pub fn next_active_player(&self, from: usize) -> usize {
        let n = self.players.len();
        if n == 0 {
            return 0;
        }
        for step in 1..=n {
            let idx = (from + step) % n;
            if !self.players[idx].finished {
                return idx;
            }
        }
        from
    }

    pub fn table_ranks(&self) -> HashSet<u8> {
        let mut ranks = HashSet::new();
        for pair in &self.table_pairs {
            ranks.insert(pair.attack.rank);
            if let Some(ref d) = pair.defense {
                ranks.insert(d.rank);
            }
        }
        ranks
    }

    pub fn undefended_count(&self) -> usize {
        self.table_pairs
            .iter()
            .filter(|p| p.defense.is_none())
            .count()
    }

    pub fn max_attack_slots(&self) -> usize {
        let Some(defender) = self.players.get(self.defender_idx) else {
            return 0;
        };
        if self.table_pairs.is_empty() {
            // Opening attack: up to five cards at once, never more than the
            // defender can answer.
            defender.hand.len().min(5)
        } else {
            self.bout_defender_cards.min(6)
        }
    }

    pub fn current_actor_id(&self) -> Option<String> {
        if self.phase != "playing" {
            return None;
        }
        self.players
            .get(self.turn_idx)
            .filter(|p| !p.finished && p.connected)
            .map(|p| p.id.clone())
    }

    pub fn is_defender(&self, actor_idx: usize) -> bool {
        actor_idx == self.defender_idx
    }

    pub fn attack(&mut self, actor_id: &str, card_ids: &[String]) -> Result<(), String> {
        self.ensure_playing()?;
        if card_ids.is_empty() {
            return Err("Выбери хотя бы одну карту".into());
        }
        let actor_idx = self.player_index(actor_id)?;
        if self.players[actor_idx].finished {
            return Err("Ты уже вышел из игры".into());
        }
        if actor_idx == self.defender_idx {
            return Err("Защищающийся не может атаковать".into());
        }
        if actor_idx != self.turn_idx {
            return Err("Сейчас ходит другой игрок".into());
        }

        let unique: HashSet<&String> = card_ids.iter().collect();
        if unique.len() != card_ids.len() {
            return Err("Одна и та же карта выбрана дважды".into());
        }

        let slots_left = self.max_attack_slots().saturating_sub(self.table_pairs.len());
        if card_ids.len() > slots_left {
            return Err("На стол больше не поместится столько карт".into());
        }

        let existing_ranks = self.table_ranks();
        let mut picked: Vec<(usize, Card)> = Vec::with_capacity(card_ids.len());
        for id in card_ids {
            let pos = self.players[actor_idx]
                .hand
                .iter()
                .position(|c| &c.id == id)
                .ok_or_else(|| format!("Карты {id} нет в руке"))?;
            picked.push((pos, self.players[actor_idx].hand[pos].clone()));
        }

        let batch_rank = picked[0].1.rank;
        if picked.iter().any(|(_, c)| c.rank != batch_rank) {
            return Err("За один заход можно класть карты только одного достоинства".into());
        }
        if !existing_ranks.is_empty() && !existing_ranks.contains(&batch_rank) {
            return Err("Подкидывать можно только карты достоинства, уже лежащего на столе".into());
        }

        let was_empty = self.table_pairs.is_empty();
        if was_empty {
            self.bout_defender_cards = self.players[self.defender_idx].hand.len();
        }
        let mut indices: Vec<usize> = picked.iter().map(|(pos, _)| *pos).collect();
        indices.sort_unstable_by(|a, b| b.cmp(a));
        for idx in indices {
            self.players[actor_idx].hand.remove(idx);
        }
        self.players[actor_idx].last_played_rank = Some(batch_rank);

        let labels: Vec<String> = picked.iter().map(|(_, c)| c.label()).collect();
        for (_, card) in picked {
            self.table_pairs.push(TablePair {
                attack: card,
                defense: None,
            });
        }

        self.passed_ids.clear();
        self.turn_idx = self.defender_idx;
        let name = self.players[actor_idx].name.clone();
        let verb = if was_empty { "ходит" } else { "подкидывает" };
        self.push_feed(
            FeedKind::Action,
            format!("{name} {verb}: {}", labels.join(", ")),
        );
        Ok(())
    }

    pub fn defend(&mut self, actor_id: &str, pair_index: usize, card_id: &str) -> Result<(), String> {
        self.ensure_playing()?;
        let actor_idx = self.player_index(actor_id)?;
        if actor_idx != self.defender_idx {
            return Err("Сейчас отбивается другой игрок".into());
        }
        if actor_idx != self.turn_idx {
            return Err("Сейчас не время отбиваться".into());
        }
        let trump = self.trump.ok_or("Козырь не задан")?;
        let pair = self
            .table_pairs
            .get(pair_index)
            .ok_or("Нет такой пары на столе")?;
        if pair.defense.is_some() {
            return Err("Эта карта уже отбита".into());
        }
        let attack_card = pair.attack.clone();

        let pos = self.players[actor_idx]
            .hand
            .iter()
            .position(|c| c.id == card_id)
            .ok_or("Карты нет в руке")?;
        let defender_card = self.players[actor_idx].hand[pos].clone();
        if !card_beats(&attack_card, &defender_card, trump) {
            return Err("Эта карта не бьёт атаку".into());
        }

        self.players[actor_idx].hand.remove(pos);
        self.players[actor_idx].last_played_rank = Some(defender_card.rank);
        self.table_pairs[pair_index].defense = Some(defender_card.clone());
        let name = self.players[actor_idx].name.clone();
        self.push_feed(
            FeedKind::Action,
            format!("{name} кроет {} → {}", attack_card.label(), defender_card.label()),
        );

        if self.table_pairs.iter().all(|p| p.defense.is_some()) {
            self.turn_idx = self.attacker_idx;
            self.passed_ids.clear();
        }
        Ok(())
    }

    pub fn can_transfer(&self, actor_idx: usize, card: &Card) -> bool {
        if !self.rules.transferable
            || actor_idx != self.defender_idx
            || self.table_pairs.is_empty()
            || self.table_pairs.iter().any(|p| p.defense.is_some())
        {
            return false;
        }
        let Some(first) = self.table_pairs.first() else {
            return false;
        };
        if card.rank != first.attack.rank {
            return false;
        }
        let next_def = self.next_active_player(self.defender_idx);
        if next_def == actor_idx {
            return false;
        }
        self.players[next_def].hand.len() >= self.table_pairs.len() + 1
    }

    pub fn transfer(&mut self, actor_id: &str, card_id: &str) -> Result<(), String> {
        self.ensure_playing()?;
        if !self.rules.transferable {
            return Err("Переводной режим выключен".into());
        }
        let actor_idx = self.player_index(actor_id)?;
        if actor_idx != self.defender_idx {
            return Err("Переводить может только защищающийся".into());
        }
        if actor_idx != self.turn_idx {
            return Err("Сейчас переводить нельзя".into());
        }
        if self.table_pairs.is_empty() || self.table_pairs.iter().any(|p| p.defense.is_some()) {
            return Err("Перевести можно только до начала отбоя".into());
        }

        let pos = self.players[actor_idx]
            .hand
            .iter()
            .position(|c| c.id == card_id)
            .ok_or("Карты нет в руке")?;
        let card = self.players[actor_idx].hand[pos].clone();
        let expected_rank = self.table_pairs[0].attack.rank;
        if card.rank != expected_rank {
            return Err("Перевести можно только картой того же достоинства".into());
        }
        let next_def = self.next_active_player(self.defender_idx);
        if next_def == actor_idx {
            return Err("Переводить не на кого".into());
        }
        if self.players[next_def].hand.len() < self.table_pairs.len() + 1 {
            return Err("У следующего игрока не хватит карт, чтобы отбиться".into());
        }

        self.players[actor_idx].hand.remove(pos);
        self.players[actor_idx].last_played_rank = Some(card.rank);
        let transferred = card.label();
        self.table_pairs.push(TablePair {
            attack: card,
            defense: None,
        });

        let old_def = self.defender_idx;
        self.attacker_idx = old_def;
        self.defender_idx = next_def;
        // Passing on hands the defence to a new player: their opening hand
        // size sets the cap for the rest of this bout.
        self.bout_defender_cards = self.players[next_def].hand.len();
        self.turn_idx = next_def;
        self.passed_ids.clear();
        let name = self.players[old_def].name.clone();
        let next_name = self.players[next_def].name.clone();
        self.push_feed(
            FeedKind::Action,
            format!("{name} переводит ход: {transferred} → {next_name}"),
        );
        Ok(())
    }

    pub fn pass_bout(&mut self, actor_id: &str) -> Result<(), String> {
        self.ensure_playing()?;
        let actor_idx = self.player_index(actor_id)?;
        if actor_idx == self.defender_idx {
            return Err("Защищающийся не пасует — он бьётся или забирает".into());
        }
        if actor_idx != self.turn_idx {
            return Err("Сейчас решает другой игрок".into());
        }
        if self.table_pairs.is_empty() {
            return Err("Стол пуст".into());
        }
        if !self.table_pairs.iter().all(|p| p.defense.is_some()) {
            return Err("Нельзя сказать «бито», пока не все карты отбиты".into());
        }
        if self.players[actor_idx].finished {
            return Err("Ты уже вышел из игры".into());
        }

        self.passed_ids.insert(actor_id.to_string());
        let name = self.players[actor_idx].name.clone();
        self.push_feed(FeedKind::Action, format!("{name}: «Бито»"));

        let n = self.players.len();
        let mut next: Option<usize> = None;
        for step in 1..n {
            let idx = (actor_idx + step) % n;
            if idx == self.defender_idx || self.players[idx].finished {
                continue;
            }
            if !self.passed_ids.contains(&self.players[idx].id) {
                next = Some(idx);
                break;
            }
        }

        if let Some(idx) = next {
            self.turn_idx = idx;
        } else {
            self.finish_bout_beaten();
        }
        Ok(())
    }

    pub fn take_cards(&mut self, actor_id: &str) -> Result<(), String> {
        self.ensure_playing()?;
        let actor_idx = self.player_index(actor_id)?;
        if actor_idx != self.defender_idx {
            return Err("Взять карты может только защищающийся".into());
        }
        if actor_idx != self.turn_idx {
            return Err("Сейчас не время забирать".into());
        }
        if self.table_pairs.is_empty() {
            return Err("На столе нет карт".into());
        }

        let mut taken = 0usize;
        for pair in self.table_pairs.drain(..) {
            self.players[actor_idx].hand.push(pair.attack);
            taken += 1;
            if let Some(d) = pair.defense {
                self.players[actor_idx].hand.push(d);
                taken += 1;
            }
        }
        let name = self.players[actor_idx].name.clone();
        self.push_feed(FeedKind::Action, format!("{name} забирает {taken} карт"));
        self.passed_ids.clear();
        self.bout_defender_cards = 0;

        // Attackers refill first; the defender keeps the cards they took.
        self.deal_round(self.attacker_idx, Some(self.defender_idx));
        self.resolve_finished(false);
        if self.phase == "finished" {
            return Ok(());
        }

        let old_def = self.defender_idx;
        self.attacker_idx = self.next_active_player(old_def);
        self.defender_idx = self.next_active_player(self.attacker_idx);
        self.turn_idx = self.attacker_idx;
        Ok(())
    }

    fn finish_bout_beaten(&mut self) {
        let old_def = self.defender_idx;
        self.table_pairs.clear();
        self.passed_ids.clear();
        self.bout_defender_cards = 0;
        self.deal_round(self.attacker_idx, None);
        self.push_feed(FeedKind::Info, "Бито — карты в отбой.");
        self.resolve_finished(true);
        if self.phase == "finished" {
            return;
        }

        self.attacker_idx = if self.players[old_def].finished {
            self.next_active_player(old_def)
        } else {
            old_def
        };
        self.defender_idx = self.next_active_player(self.attacker_idx);
        self.turn_idx = self.attacker_idx;
    }

    /// Handles players who got rid of their last card. Only called once the
    /// deck is empty and the current bout has been resolved.
    fn resolve_finished(&mut self, beaten: bool) {
        if !self.deck.is_empty() {
            return;
        }
        let active_count = self.active_count();
        if active_count <= 1 {
            self.finish_game();
            return;
        }

        let zeros: Vec<usize> = (0..self.players.len())
            .filter(|&i| !self.players[i].finished && self.players[i].hand.is_empty())
            .collect();
        if zeros.is_empty() {
            return;
        }

        if zeros.len() >= active_count {
            // Everybody emptied their hand in the same bout. The defender who
            // covered the final attack is the winner; the primary attacker is
            // the fool (classic two-player finish).
            let fool_idx = if self.attacker_idx != self.defender_idx
                && zeros.contains(&self.attacker_idx)
            {
                self.attacker_idx
            } else {
                zeros[0]
            };
            let mut order: Vec<usize> = Vec::new();
            if zeros.contains(&self.defender_idx) && self.defender_idx != fool_idx {
                order.push(self.defender_idx);
            }
            for &idx in &zeros {
                if idx != fool_idx && !order.contains(&idx) {
                    order.push(idx);
                }
            }
            for idx in order {
                self.finish_player(idx);
            }
        } else {
            let mut order = zeros.clone();
            if beaten && zeros.contains(&self.defender_idx) {
                order.retain(|&i| i != self.defender_idx);
                order.insert(0, self.defender_idx);
            }
            for idx in order {
                if !self.players[idx].finished {
                    self.finish_player(idx);
                }
            }
        }

        if self.active_count() <= 1 {
            self.finish_game();
        }
    }

    fn finish_player(&mut self, idx: usize) {
        if self.players[idx].finished {
            return;
        }
        self.players[idx].finished = true;
        let id = self.players[idx].id.clone();
        let name = self.players[idx].name.clone();
        if self.players[idx].last_played_rank == Some(6) {
            self.pagon_by.push(id.clone());
            self.push_feed(
                FeedKind::Info,
                format!("{name} уходит на шестёрке — это пагон!"),
            );
        }
        if !self.winner_ids.contains(&id) {
            self.winner_ids.push(id);
        }
        self.push_feed(FeedKind::Win, format!("{name} вышел из игры."));
    }

    fn finish_game(&mut self) {
        self.phase = "finished".to_string();
        self.turn_idx = self.attacker_idx;
        if let Some(loser) = self.players.iter().find(|p| !p.finished) {
            self.loser_id = Some(loser.id.clone());
            let name = loser.name.clone();
            self.push_feed(FeedKind::Win, format!("Дурак — {name}!"));
        } else {
            self.push_feed(FeedKind::Win, "Партия окончена.");
        }
    }

    fn deal_round(&mut self, start_idx: usize, skip_idx: Option<usize>) {
        if !self.rules.allow_draw {
            return;
        }
        let n = self.players.len();
        if n == 0 {
            return;
        }
        for step in 0..n {
            let idx = (start_idx + step) % n;
            if Some(idx) == skip_idx || self.players[idx].finished {
                continue;
            }
            while self.players[idx].hand.len() < 6 && !self.deck.is_empty() {
                if let Some(card) = self.deck.pop() {
                    self.players[idx].hand.push(card);
                }
            }
        }
    }

    fn ensure_playing(&self) -> Result<(), String> {
        if self.phase != "playing" {
            Err("Партия сейчас не идёт".into())
        } else {
            Ok(())
        }
    }

    pub fn player_index(&self, id: &str) -> Result<usize, String> {
        self.players
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| "Игрок не найден".into())
    }

    pub fn snapshot_for(&self, viewer_id: &str) -> GameSnapshot {
        let my_hand = self
            .players
            .iter()
            .find(|p| p.id == viewer_id)
            .map(|p| p.hand.clone())
            .unwrap_or_default();

        let players_public = self
            .players
            .iter()
            .map(|p| PlayerPublic {
                id: p.id.clone(),
                name: p.name.clone(),
                is_bot: p.is_bot,
                connected: p.connected,
                card_count: p.hand.len(),
                stack: None,
                current_bet: 0,
                folded: false,
                all_in: false,
                is_dealer: false,
                is_small_blind: false,
                is_big_blind: false,
                last_action: None,
                eliminated: false,
            })
            .collect();

        let turn_id = if self.phase == "playing" {
            self.players
                .get(self.turn_idx)
                .filter(|p| !p.finished)
                .map(|p| p.id.clone())
        } else {
            None
        };

        let mut lucky_ids: Vec<String> = self.lucky_ids.iter().cloned().collect();
        lucky_ids.sort();

        let mut passed_ids: Vec<String> = self.passed_ids.iter().cloned().collect();
        passed_ids.sort();

        GameSnapshot {
            room_id: self.room_id.clone(),
            mode: GameMode::Durak,
            phase: self.phase.clone(),
            viewer_id: viewer_id.to_string(),
            config: RoomConfig {
                luck_percent: self.luck_percent,
                durak_rules: Some(self.rules.clone()),
                poker_rules: None,
            },
            trump: self.trump,
            trump_card: self.deck.first().cloned(),
            deck_count: self.deck.len(),
            attacker_id: self.players.get(self.attacker_idx).map(|p| p.id.clone()),
            defender_id: self.players.get(self.defender_idx).map(|p| p.id.clone()),
            turn_id,
            passed_ids,
            table_pairs: self.table_pairs.clone(),
            players: players_public,
            my_hand,
            winner_ids: self.winner_ids.clone(),
            loser_id: self.loser_id.clone(),
            last_event: self.last_event.clone(),
            feed: self.feed.clone(),
            poker: None,
            revealed_hands: Vec::new(),
            lucky_ids,
            banter: self.banter.clone(),
            pagon_by: self.pagon_by.clone(),
            max_attack_slots: self.max_attack_slots(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_core::bot_ai::{decide_durak_move, BotAction};
    use crate::net::protocol::{BotConfig, BotDifficulty};

    fn card(code: &str) -> Card {
        if code == "JK" || code == "JOKER" {
            return Card::joker();
        }
        let (rank_part, suit_part) = code.split_at(code.len() - 1);
        let suit_part = suit_part.to_ascii_lowercase();
        let rank = match rank_part {
            "J" => 11,
            "Q" => 12,
            "K" => 13,
            "A" => 14,
            other => other.parse::<u8>().expect("rank"),
        };
        let suit = match suit_part.as_str() {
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

    fn ids(cards: &[Card]) -> Vec<String> {
        cards.iter().map(|c| c.id.clone()).collect()
    }

    fn three_player_position(
        p0: &[&str],
        p1: &[&str],
        p2: &[&str],
        deck: &[&str],
    ) -> DurakEngine {
        DurakEngine::test_position(
            vec![hand(p0), hand(p1), hand(p2)],
            hand(deck),
            Suit::Hearts,
            0,
            1,
        )
    }

    #[test]
    fn decks_have_expected_sizes_and_unique_cards() {
        for (size, expected_min) in [(24, 9u8), (36, 6u8), (52, 2u8)] {
            let deck = build_deck(size);
            assert_eq!(deck.len(), size as usize);
            assert_eq!(deck.iter().map(|c| &c.id).collect::<HashSet<_>>().len(), deck.len() as usize);
            assert!(deck.iter().all(|c| c.rank >= expected_min && c.rank <= 14 && !c.joker));
        }
        let poker = crate::game_core::deck::build_poker_deck();
        assert_eq!(poker.len(), 52);
        assert_eq!(poker.iter().map(|c| &c.id).collect::<HashSet<_>>().len(), 52);
    }

    #[test]
    fn beating_rules_are_correct() {
        assert!(card_beats(&card("6c"), &card("7c"), Suit::Hearts));
        assert!(!card_beats(&card("7c"), &card("6c"), Suit::Hearts));
        assert!(card_beats(&card("Ac"), &card("6h"), Suit::Hearts));
        assert!(card_beats(&card("6h"), &card("Ah"), Suit::Hearts));
        assert!(card_beats(&card("6c"), &card("Ah"), Suit::Hearts));
        assert!(!card_beats(&card("6h"), &card("Ac"), Suit::Hearts));
        assert!(card_beats(&card("6c"), &card("JK"), Suit::Hearts));
        assert!(!card_beats(&card("JK"), &card("6h"), Suit::Hearts));
        assert!(card_beats(&card("JK"), &card("JOKER"), Suit::Hearts));
    }

    #[test]
    fn attack_defend_pass_refills_and_advances() {
        let mut e = DurakEngine::test_position(
            vec![
                hand(&["6c", "8c", "9c", "10c", "Jc", "Qc"]),
                hand(&["7c", "8d", "9d", "10d", "Jd", "Qd"]),
            ],
            hand(&["AH", "AD", "AC", "AS", "KH", "KD"]),
            Suit::Hearts,
            0,
            1,
        );
        e.attack("p0", &["6c".to_string()]).unwrap();
        assert_eq!(e.table_pairs.len(), 1);
        assert_eq!(e.current_actor_id().as_deref(), Some("p1"));
        e.defend("p1", 0, "7c").unwrap();
        assert_eq!(e.current_actor_id().as_deref(), Some("p0"));
        e.pass_bout("p0").unwrap();
        assert!(e.table_pairs.is_empty());
        assert_eq!(e.players[0].hand.len(), 6);
        assert_eq!(e.players[1].hand.len(), 6);
        assert_eq!(e.deck.len(), 4);
        // The defender who covered the attack becomes the next attacker.
        assert_eq!(e.attacker_idx, 1);
        assert_eq!(e.defender_idx, 0);
        assert_eq!(e.current_actor_id().as_deref(), Some("p1"));
    }

    #[test]
    fn opening_batch_must_share_rank_and_fit_slots() {
        let mut e = DurakEngine::test_position(
            vec![
                hand(&["6c", "6d", "7c", "8c", "9c", "10c"]),
                hand(&["Ac", "Ad", "Kc", "Kd", "Qc", "Qd"]),
            ],
            hand(&["2c"]),
            Suit::Hearts,
            0,
            1,
        );
        assert!(e.attack("p0", &["6c".into(), "7c".into()]).is_err());
        assert!(e.table_pairs.is_empty());
        assert_eq!(e.players[0].hand.len(), 6);
        // Five slots at the opening, six cards in hand, but only two cards of
        // the same rank are available here.
        e.attack("p0", &["6c".into(), "6d".into()]).unwrap();
        assert_eq!(e.table_pairs.len(), 2);
        assert_eq!(e.current_actor_id().as_deref(), Some("p1"));
        assert_eq!(e.players[0].hand.len(), 4);
    }

    #[test]
    fn bout_limit_uses_defenders_opening_hand_not_remaining_cards() {
        let mut e = DurakEngine::test_position(
            vec![
                hand(&["6c", "8h", "8s", "9c", "10c", "Jc"]),
                hand(&["8d", "7d", "9s"]),
            ],
            vec![],
            Suit::Diamonds,
            0,
            1,
        );
        e.attack("p0", &["6c".to_string()]).unwrap();
        // The defender started the bout with three cards and covered with a
        // trump eight. Two cards remain in hand, but the bout still allows
        // three attacks in total — so both remaining eights can be tossed.
        e.defend("p1", 0, "8d").unwrap();
        assert_eq!(e.players[1].hand.len(), 2);
        assert_eq!(e.snapshot_for("p0").max_attack_slots, 3);
        e.attack("p0", &["8h".to_string()]).unwrap();
        e.defend("p1", 1, "7d").unwrap();
        assert_eq!(e.players[1].hand.len(), 1);
        assert_eq!(e.max_attack_slots(), 3);
        e.attack("p0", &["8s".to_string()]).unwrap();
        assert_eq!(e.table_pairs.len(), 3);
    }

    #[test]
    fn defence_is_limited_to_current_defender_and_valid_cards() {
        let mut e = three_player_position(
            &["6c", "8c", "9c", "10c", "Jc", "Qc"],
            &["7d", "9d", "10d", "Jd", "Qd", "Kd"],
            &["8h", "9h", "10h", "Jh", "Qh", "Kh"],
            &["2c", "3c", "4c", "5c"],
        );
        e.attack("p0", &["6c".into()]).unwrap();
        assert!(e.defend("p0", 0, "8c").is_err());
        assert!(e.defend("p2", 0, "8h").is_err());
        assert!(e.defend("p1", 0, "7d").is_err());
        let before = e.snapshot_for("p1").my_hand;
        assert!(e.defend("p1", 0, "7d").is_err());
        assert_eq!(before, e.players[1].hand);
        assert_eq!(e.table_pairs.len(), 1);
        assert!(e.defend("p1", 0, "8h").is_err());
    }

    #[test]
    fn transfer_chain_and_take_do_not_refill_defender() {
        let mut e = three_player_position(
            &["6c", "8c", "9c", "10c", "Jc", "Qc"],
            &["6d", "7s", "8d", "9d", "10d", "Jd"],
            &["8h", "9h", "10h", "Jh", "Qh", "Kh"],
            &["6s", "7c", "8c", "9c", "10c"],
        );
        e.attack("p0", &["6c".into()]).unwrap();
        // p2 has enough cards (6 >= 1 + 1), so p1 may transfer with 6d.
        e.transfer("p1", "6d").unwrap();
        assert_eq!(e.attacker_idx, 1);
        assert_eq!(e.defender_idx, 2);
        assert_eq!(e.table_pairs.len(), 2);
        assert_eq!(e.players[1].hand.len(), 5);
        let before_take = e.players[2].hand.len();
        e.take_cards("p2").unwrap();
        // Defender keeps both table cards and does not draw. Attackers p0/p1
        // each refill to six while cards remain in the deck.
        assert_eq!(e.players[2].hand.len(), before_take + 2);
        assert_eq!(e.players[0].hand.len(), 6);
        assert_eq!(e.players[1].hand.len(), 6);
        assert_eq!(e.attacker_idx, 0);
        assert_eq!(e.defender_idx, 1);
        assert_eq!(e.current_actor_id().as_deref(), Some("p0"));
    }

    #[test]
    fn transfer_requires_enough_cards_in_next_hand() {
        let mut e = three_player_position(
            &["6c", "8c", "9c", "10c", "Jc", "Qc"],
            &["6d", "7s", "8d", "9d", "10d", "Jd"],
            &["Kh"],
            &["6s", "7c", "8c"],
        );
        e.attack("p0", &["6c".into()]).unwrap();
        assert!(e.transfer("p1", "6d").is_err());
        assert_eq!(e.defender_idx, 1);
        assert_eq!(e.players[1].hand.len(), 6);
        assert_eq!(e.players[2].hand.len(), 1);
    }

    #[test]
    fn transfer_can_be_disabled() {
        let mut e = three_player_position(
            &["6c", "8c", "9c", "10c", "Jc", "Qc"],
            &["6d", "7s", "8d", "9d", "10d", "Jd"],
            &["8h", "9h", "10h", "Jh", "Qh", "Kh"],
            &[],
        );
        e.rules.transferable = false;
        e.attack("p0", &["6c".into()]).unwrap();
        assert!(e.transfer("p1", "6d").is_err());
    }

    #[test]
    fn last_cards_defended_both_empty_makes_attacker_the_fool() {
        let mut e = DurakEngine::test_position(
            vec![hand(&["6c"]), hand(&["7c"])],
            vec![],
            Suit::Hearts,
            0,
            1,
        );
        e.attack("p0", &["6c".into()]).unwrap();
        e.defend("p1", 0, "7c").unwrap();
        // All covered; the attacker has nothing to toss and finishes the bout.
        e.pass_bout("p0").unwrap();
        assert_eq!(e.phase, "finished");
        assert_eq!(e.loser_id.as_deref(), Some("p0"));
        assert_eq!(e.winner_ids, vec!["p1".to_string()]);
        assert!(e.players[1].finished);
        assert!(!e.players[0].finished);
    }

    #[test]
    fn empty_handed_attacker_wins_if_defender_takes() {
        let mut e = DurakEngine::test_position(
            vec![hand(&["6c"]), hand(&["7d"])],
            vec![],
            Suit::Hearts,
            0,
            1,
        );
        e.attack("p0", &["6c".into()]).unwrap();
        e.take_cards("p1").unwrap();
        assert_eq!(e.phase, "finished");
        assert_eq!(e.loser_id.as_deref(), Some("p1"));
        assert_eq!(e.winner_ids, vec!["p0".to_string()]);
        assert_eq!(e.players[1].hand.len(), 2);
    }

    #[test]
    fn co_attacker_can_toss_only_matching_ranks_and_passes_end_bout() {
        let mut e = three_player_position(
            &["6c", "8c", "9c", "10c", "Jc", "Qc"],
            &["7c", "8d", "9d", "10d", "Jd", "Qd"],
            &["6h", "6s", "Kh", "Qh", "Jh", "10h"],
            &["2c", "3c", "4c"],
        );
        e.attack("p0", &["6c".into()]).unwrap();
        e.defend("p1", 0, "7c").unwrap();
        // Turn returns to the primary attacker.
        assert_eq!(e.current_actor_id().as_deref(), Some("p0"));
        e.pass_bout("p0").unwrap();
        assert_eq!(e.current_actor_id().as_deref(), Some("p2"));
        assert!(e.attack("p2", &["Kh".into()]).is_err());
        e.attack("p2", &["6h".into(), "6s".into()]).unwrap();
        assert_eq!(e.table_pairs.len(), 3);
        assert_eq!(e.current_actor_id().as_deref(), Some("p1"));
        // p1 has no hearts and no matching spades, so they take all three
        // attacks. The defender does not draw after taking.
        let before = e.players[1].hand.len();
        e.take_cards("p1").unwrap();
        // Four cards on the table: 6c + 7c (covered) and 6h + 6s (uncovered).
        assert_eq!(e.players[1].hand.len(), before + 4);
        assert_eq!(e.players[1].hand.len(), 9);
    }

    #[test]
    fn passing_all_attackers_completes_bout() {
        let mut e = three_player_position(
            &["6c", "8c", "9c", "10c", "Jc", "Qc"],
            &["7c", "8d", "9d", "10d", "Jd", "Qd"],
            &["6h", "7h", "Kh", "Qh", "Jh", "10h"],
            &["2c", "3c", "4c", "5c"],
        );
        e.attack("p0", &["6c".into()]).unwrap();
        e.defend("p1", 0, "7c").unwrap();
        e.pass_bout("p0").unwrap();
        assert_eq!(e.current_actor_id().as_deref(), Some("p2"));
        e.pass_bout("p2").unwrap();
        assert!(e.table_pairs.is_empty());
        assert_eq!(e.current_actor_id().as_deref(), Some("p1"));
        assert_eq!(e.attacker_idx, 1);
        assert_eq!(e.defender_idx, 2);
    }

    #[test]
    fn joker_luck_is_rolled_for_everyone_and_beats_any_card() {
        let make_session = |luck: u8| {
            let mut e = DurakEngine::new(
                "T".into(),
                DurakRules {
                    deck_size: 36,
                    max_players: 3,
                    transferable: true,
                    allow_draw: true,
                },
                luck,
            );
            e.luck_percent = luck;
            e.add_player("a".into(), "Аня".into(), false).unwrap();
            e.add_player("b".into(), "Бот".into(), true).unwrap();
            e.start_game().unwrap();
            e
        };
        let lucky = make_session(100);
        assert_eq!(lucky.lucky_ids.len(), 2);
        assert!(lucky.players.iter().all(|p| p.hand.iter().any(|c| c.joker)));
        let unlucky = make_session(0);
        assert!(unlucky.lucky_ids.is_empty());
        assert!(unlucky.players.iter().all(|p| p.hand.iter().all(|c| !c.joker)));
        assert!(lucky.feed.iter().any(|f| f.kind == FeedKind::Luck));
    }

    #[test]
    fn bot_games_finish_for_two_to_five_players() {
        let difficulties = [
            BotDifficulty::Easy,
            BotDifficulty::Medium,
            BotDifficulty::Hard,
            BotDifficulty::Hard,
            BotDifficulty::Medium,
        ];
        for n in 2..=5usize {
            for round in 0..6 {
                let mut e = DurakEngine::new(
                    "SIM".into(),
                    DurakRules {
                        deck_size: if round % 2 == 0 { 36 } else { 52 },
                        max_players: n as u8,
                        transferable: round % 3 != 0,
                        allow_draw: true,
                    },
                    [0, 7, 15][round % 3],
                );
                let mut cfgs = Vec::new();
                for i in 0..n {
                    e.add_player(format!("p{i}"), format!("Бот {i}"), true).unwrap();
                    let d = difficulties[(i + round) % difficulties.len()];
                    cfgs.push(BotConfig::for_difficulty(d, round % 2 == 0, None));
                }
                e.start_game().unwrap();
                let mut steps = 0;
                while e.phase == "playing" && steps < 8000 {
                    let actor = e.current_actor_id().expect("actor while playing");
                    let idx = e.player_index(&actor).unwrap();
                    let action = decide_durak_move(&e, &actor, &cfgs[idx]);
                    let debug_action = format!("{action:?}");
                    let result = match action {
                        BotAction::Attack(cards) => e.attack(&actor, &cards),
                        BotAction::Defend { pair_index, card_id } => e.defend(&actor, pair_index, &card_id),
                        BotAction::Transfer(card_id) => e.transfer(&actor, &card_id),
                        BotAction::Pass => e.pass_bout(&actor),
                        BotAction::Take => e.take_cards(&actor),
                    };
                    result.unwrap_or_else(|err| {
                        panic!("n={n} round={round} step={steps} actor={actor} action={debug_action}: {err}\nfeed={:?}", e.feed.iter().rev().take(6).map(|f| &f.text).collect::<Vec<_>>())
                    });
                    steps += 1;
                }
                assert_eq!(e.phase, "finished", "n={n} round={round} steps={steps}");
                assert!(e.loser_id.is_some());
                assert_eq!(e.winner_ids.len(), n - 1);
            }
        }
    }

    #[test]
    fn finishing_on_a_six_hangs_a_pagon_on_the_fool() {
        // p0 leads with their only card — a six. p1 takes, p0 goes out.
        let mut e = DurakEngine::test_position(
            vec![hand(&["6s"]), hand(&["8h", "9h"])],
            vec![],
            Suit::Hearts,
            0,
            1,
        );
        e.attack("p0", &["6s".to_string()]).unwrap();
        e.take_cards("p1").unwrap();
        assert_eq!(e.phase, "finished");
        assert_eq!(e.loser_id.as_deref(), Some("p1"));
        assert_eq!(e.pagon_by, vec!["p0".to_string()]);
        assert_eq!(e.snapshot_for("p1").pagon_by, vec!["p0".to_string()]);

        // Same line, but the last card is a seven — no pagon.
        let mut e = DurakEngine::test_position(
            vec![hand(&["7s"]), hand(&["8h", "9h"])],
            vec![],
            Suit::Hearts,
            0,
            1,
        );
        e.attack("p0", &["7s".to_string()]).unwrap();
        e.take_cards("p1").unwrap();
        assert_eq!(e.phase, "finished");
        assert!(e.pagon_by.is_empty());
    }
}

impl DurakEngine {
    #[cfg(test)]
    pub(crate) fn test_position(
        hands: Vec<Vec<Card>>,
        deck: Vec<Card>,
        trump: Suit,
        attacker_idx: usize,
        defender_idx: usize,
    ) -> Self {
        let players = hands
            .into_iter()
            .enumerate()
            .map(|(i, hand)| DurakPlayer {
                id: format!("p{i}"),
                name: format!("Игрок {i}"),
                is_bot: false,
                connected: true,
                hand,
                finished: false,
                lucky: false,
                last_played_rank: None,
            })
            .collect::<Vec<_>>();
        let mut e = Self::new(
            "TEST".to_string(),
            DurakRules {
                deck_size: 36,
                max_players: 6,
                transferable: true,
                allow_draw: true,
            },
            0,
        );
        e.players = players;
        e.deck = deck;
        e.trump = Some(trump);
        e.attacker_idx = attacker_idx;
        e.defender_idx = defender_idx;
        e.turn_idx = attacker_idx;
        e.phase = "playing".to_string();
        e
    }
}
