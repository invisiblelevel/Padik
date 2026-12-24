use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};

use rand::Rng;
use serde::Deserialize;
use uuid::Uuid;

use crate::net::protocol::{
    BanterLine, BotConfig, BotDifficulty, ClientCommand, FeedKind, GameMode, GameSnapshot,
    RoomConfig,
};

use super::bot_ai::{decide_durak_move, BotAction};
use super::durak::DurakEngine;
use super::poker::{PokerEngine, STREET_PREFLOP};
use super::poker_ai::{decide_poker_action, poker_bot_fallback};

#[derive(Debug, Clone, Deserialize)]
struct BanterVariant {
    ru: String,
    en: String,
}

type BanterPool = HashMap<String, Vec<BanterVariant>>;

fn banter_pool() -> &'static BanterPool {
    static POOL: OnceLock<BanterPool> = OnceLock::new();
    POOL.get_or_init(|| {
        serde_json::from_str(include_str!("banter.json")).expect("bundled banter.json must be valid")
    })
}

#[derive(Debug, Clone)]
struct BotSpeechContext {
    trigger: &'static str,
    target: Option<String>,
    used_trump: bool,
}

#[derive(Debug, Default)]
struct BanterState {
    cooldown_until: u64,
    recent: VecDeque<String>,
}

#[derive(Debug)]
pub enum GameEngine {
    Durak(DurakEngine),
    Poker(PokerEngine),
}

impl GameEngine {
    pub fn mode(&self) -> GameMode {
        match self {
            GameEngine::Durak(_) => GameMode::Durak,
            GameEngine::Poker(_) => GameMode::Poker,
        }
    }

    pub fn phase(&self) -> &str {
        match self {
            GameEngine::Durak(e) => &e.phase,
            GameEngine::Poker(e) => &e.phase,
        }
    }

    pub fn add_player(&mut self, id: String, name: String, is_bot: bool) -> Result<(), String> {
        match self {
            GameEngine::Durak(e) => e.add_player(id, name, is_bot),
            GameEngine::Poker(e) => e.add_player(id, name, is_bot),
        }
    }

    pub fn contains_player(&self, id: &str) -> bool {
        match self {
            GameEngine::Durak(e) => e.players.iter().any(|p| p.id == id),
            GameEngine::Poker(e) => e.players.iter().any(|p| p.id == id),
        }
    }

    pub fn is_bot(&self, id: &str) -> bool {
        match self {
            GameEngine::Durak(e) => e.players.iter().any(|p| p.id == id && p.is_bot),
            GameEngine::Poker(e) => e.players.iter().any(|p| p.id == id && p.is_bot),
        }
    }

    pub fn player_name(&self, id: &str) -> Option<String> {
        match self {
            GameEngine::Durak(e) => e.players.iter().find(|p| p.id == id).map(|p| p.name.clone()),
            GameEngine::Poker(e) => e.players.iter().find(|p| p.id == id).map(|p| p.name.clone()),
        }
    }

    pub fn remove_lobby_player(&mut self, id: &str) {
        match self {
            GameEngine::Durak(e) => e.remove_lobby_player(id),
            GameEngine::Poker(e) => e.remove_lobby_player(id),
        }
    }

    pub fn set_connected(&mut self, id: &str, connected: bool) {
        match self {
            GameEngine::Durak(e) => e.set_connected(id, connected),
            GameEngine::Poker(e) => e.set_connected(id, connected),
        }
    }

    pub fn start_game(&mut self) -> Result<(), String> {
        match self {
            GameEngine::Durak(e) => e.start_game(),
            GameEngine::Poker(e) => e.start_game(),
        }
    }

    pub fn next_hand(&mut self) -> Result<(), String> {
        match self {
            GameEngine::Durak(_) => Err("В Дураке следующая раздача начинается реваншем".into()),
            GameEngine::Poker(e) => e.next_hand(),
        }
    }

    pub fn current_actor_id(&self) -> Option<String> {
        match self {
            GameEngine::Durak(e) => e.current_actor_id(),
            GameEngine::Poker(e) => e.current_actor_id(),
        }
    }

    pub fn snapshot_for(&self, viewer_id: &str) -> GameSnapshot {
        match self {
            GameEngine::Durak(e) => e.snapshot_for(viewer_id),
            GameEngine::Poker(e) => e.snapshot_for(viewer_id),
        }
    }

    fn set_banter(&mut self, line: Option<BanterLine>) {
        match self {
            GameEngine::Durak(e) => e.set_banter(line),
            GameEngine::Poker(e) => e.set_banter(line),
        }
    }

    fn banter_context(&self, actor_id: &str, command: &ClientCommand) -> BotSpeechContext {
        match self {
            GameEngine::Durak(e) => {
                let Ok(idx) = e.player_index(actor_id) else {
                    return BotSpeechContext { trigger: "pass", target: None, used_trump: false };
                };
                let hand = &e.players[idx].hand;
                let trump = e.trump;
                let defender = e.players.get(e.defender_idx);
                let attacker = e.players.get(e.attacker_idx);
                let is_trump = |c: &crate::net::protocol::Card| {
                    c.joker || (trump.is_some() && Some(c.suit) == trump)
                };
                match command {
                    ClientCommand::DurakAttack { card_ids } => {
                        let used_trump = card_ids.iter().any(|id| {
                            hand.iter().find(|c| &c.id == id).map(is_trump).unwrap_or(false)
                        });
                        BotSpeechContext {
                            trigger: "attack",
                            target: defender.map(|p| p.name.clone()),
                            used_trump,
                        }
                    }
                    ClientCommand::DurakDefend { card_id, .. } => {
                        let used_trump = hand
                            .iter()
                            .find(|c| &c.id == card_id)
                            .map(is_trump)
                            .unwrap_or(false);
                        BotSpeechContext {
                            trigger: "defend",
                            target: attacker.map(|p| p.name.clone()),
                            used_trump,
                        }
                    }
                    ClientCommand::DurakTransfer { .. } => {
                        let next = e.players.get(e.next_active_player(e.defender_idx));
                        BotSpeechContext {
                            trigger: "transfer",
                            target: next.map(|p| p.name.clone()),
                            used_trump: false,
                        }
                    }
                    ClientCommand::DurakTake => BotSpeechContext {
                        trigger: "take",
                        target: attacker.map(|p| p.name.clone()),
                        used_trump: false,
                    },
                    ClientCommand::DurakPass => BotSpeechContext {
                        trigger: "pass",
                        target: None,
                        used_trump: false,
                    },
                    _ => BotSpeechContext { trigger: "pass", target: None, used_trump: false },
                }
            }
            GameEngine::Poker(e) => {
                let target = e
                    .players
                    .iter()
                    .find(|p| p.id != actor_id && !p.folded)
                    .or_else(|| e.players.iter().find(|p| p.id != actor_id))
                    .map(|p| p.name.clone());
                let (trigger, used_trump) = match command {
                    ClientCommand::PokerAction { action, .. } => match action.to_lowercase().as_str() {
                        "raise" => ("attack", false),
                        "call" => ("defend", false),
                        "check" | "fold" => ("pass", false),
                        _ => ("pass", false),
                    },
                    _ => ("pass", false),
                };
                BotSpeechContext { trigger, target, used_trump }
            }
        }
    }

    pub fn apply_action(&mut self, actor_id: &str, command: &ClientCommand) -> Result<(), String> {
        match self {
            GameEngine::Durak(e) => match command {
                ClientCommand::DurakAttack { card_ids } => e.attack(actor_id, card_ids),
                ClientCommand::DurakDefend {
                    pair_index,
                    card_id,
                } => e.defend(actor_id, *pair_index, card_id),
                ClientCommand::DurakTransfer { card_id } => e.transfer(actor_id, card_id),
                ClientCommand::DurakPass => e.pass_bout(actor_id),
                ClientCommand::DurakTake => e.take_cards(actor_id),
                _ => Err("Это действие не относится к Дураку".into()),
            },
            GameEngine::Poker(e) => match command {
                ClientCommand::PokerAction { action, amount } => {
                    e.poker_action(actor_id, action, *amount)
                }
                _ => Err("Это действие не относится к покеру".into()),
            },
        }
    }

    fn decide_bot(&self, bot_id: &str, cfg: &BotConfig) -> Result<ClientCommand, String> {
        match self {
            GameEngine::Durak(e) => {
                let action = decide_durak_move(e, bot_id, cfg);
                Ok(match action {
                    BotAction::Attack(card_ids) => ClientCommand::DurakAttack { card_ids },
                    BotAction::Defend {
                        pair_index,
                        card_id,
                    } => ClientCommand::DurakDefend {
                        pair_index,
                        card_id,
                    },
                    BotAction::Transfer(card_id) => ClientCommand::DurakTransfer { card_id },
                    BotAction::Pass => ClientCommand::DurakPass,
                    BotAction::Take => ClientCommand::DurakTake,
                })
            }
            GameEngine::Poker(e) => {
                let (action, amount) = decide_poker_action(e, bot_id, cfg)
                    .unwrap_or_else(|_| poker_bot_fallback(e, bot_id));
                Ok(ClientCommand::PokerAction { action, amount })
            }
        }
    }

    fn fallback_bot_command(&self, bot_id: &str) -> Option<ClientCommand> {
        match self {
            GameEngine::Durak(e) => {
                let idx = e.players.iter().position(|p| p.id == bot_id)?;
                if idx == e.defender_idx {
                    if !e.table_pairs.is_empty() {
                        Some(ClientCommand::DurakTake)
                    } else {
                        None
                    }
                } else if !e.table_pairs.is_empty()
                    && e.table_pairs.iter().all(|p| p.defense.is_some())
                {
                    Some(ClientCommand::DurakPass)
                } else {
                    None
                }
            }
            GameEngine::Poker(e) => {
                let (action, amount) = poker_bot_fallback(e, bot_id);
                Some(ClientCommand::PokerAction { action, amount })
            }
        }
    }
}

#[derive(Debug)]
pub struct LocalSession {
    pub room_id: String,
    pub host_player_id: String,
    pub engine: GameEngine,
    pub bot_configs: HashMap<String, BotConfig>,
    pub bot_seq: u32,
    banter_seq: u64,
    banter_action_seq: u64,
    banter_states: HashMap<String, BanterState>,
}

impl LocalSession {
    pub fn create(mode: GameMode, host_name: String, config: RoomConfig) -> Self {
        let config = config.sanitized();
        let room_id = Uuid::new_v4().to_string()[..6].to_uppercase();
        let host_player_id = "host".to_string();
        let engine = match mode {
            GameMode::Durak => GameEngine::Durak(DurakEngine::new(
                room_id.clone(),
                config.durak(),
                config.luck_percent,
            )),
            GameMode::Poker => GameEngine::Poker(PokerEngine::new(
                room_id.clone(),
                config.poker(),
                config.luck_percent,
            )),
        };
        let mut session = Self {
            room_id,
            host_player_id,
            engine,
            bot_configs: HashMap::new(),
            bot_seq: 0,
            banter_seq: 0,
            banter_action_seq: 0,
            banter_states: HashMap::new(),
        };
        // The host is always allowed to join their own fresh table.
        let _ = session
            .engine
            .add_player(session.host_player_id.clone(), host_name, false);
        session
    }

    pub fn mode(&self) -> GameMode {
        self.engine.mode()
    }

    pub fn phase(&self) -> &str {
        self.engine.phase()
    }

    pub fn snapshot(&self) -> GameSnapshot {
        self.engine.snapshot_for(&self.host_player_id)
    }

    pub fn snapshot_for(&self, viewer_id: &str) -> GameSnapshot {
        self.engine.snapshot_for(viewer_id)
    }

    pub fn add_bot(
        &mut self,
        difficulty: BotDifficulty,
        adaptive: Option<bool>,
        luck_jitter: Option<f32>,
    ) -> Result<(), String> {
        if self.phase() != "lobby" {
            return Err("Ботов можно добавлять только до раздачи".into());
        }
        self.bot_seq += 1;
        let bot_id = format!("bot_{}", self.bot_seq);
        let label = difficulty.label();
        let existing = match &self.engine {
            GameEngine::Durak(e) => e
                .players
                .iter()
                .filter(|p| p.is_bot && p.name.starts_with(label))
                .count(),
            GameEngine::Poker(e) => e
                .players
                .iter()
                .filter(|p| p.is_bot && p.name.starts_with(label))
                .count(),
        };
        let name = if existing == 0 {
            label.to_string()
        } else {
            format!("{label} {}", existing + 1)
        };
        self.engine
            .add_player(bot_id.clone(), name, true)?;
        self.bot_configs.insert(
            bot_id,
            BotConfig::for_difficulty(difficulty, adaptive.unwrap_or(false), luck_jitter),
        );
        Ok(())
    }

    /// Applies a command on behalf of a player. Lobby/host commands are
    /// permitted only for the host; gameplay commands are checked by engines.
    pub fn apply_as(&mut self, actor_id: &str, cmd: ClientCommand) -> Result<(), String> {
        if !self.engine.contains_player(actor_id) {
            return Err("Игрок не найден в комнате".into());
        }
        match cmd {
            ClientCommand::AddBot {
                difficulty,
                adaptive,
                luck_jitter,
            } => {
                self.require_host(actor_id)?;
                self.add_bot(difficulty, adaptive, luck_jitter)?;
            }
            ClientCommand::StartGame => {
                self.require_host(actor_id)?;
                if self.phase() != "lobby" {
                    return Err("Партия уже идёт".into());
                }
                self.engine.start_game()?;
                self.run_bots();
            }
            ClientCommand::Rematch => {
                self.require_host(actor_id)?;
                let poker_between_hands = self.mode() == GameMode::Poker && self.phase() == "hand_over";
                if self.phase() != "finished" && !poker_between_hands {
                    return Err("Реванш доступен после окончания партии".into());
                }
                self.engine.start_game()?;
                self.run_bots();
            }
            ClientCommand::NextHand => {
                self.require_host(actor_id)?;
                self.engine.next_hand()?;
                self.run_bots();
            }
            other => {
                self.engine.apply_action(actor_id, &other)?;
                self.run_bots();
            }
        }
        Ok(())
    }

    fn require_host(&self, actor_id: &str) -> Result<(), String> {
        if actor_id == self.host_player_id {
            Ok(())
        } else {
            Err("Это может сделать только хозяин стола".into())
        }
    }

    pub fn set_connected(&mut self, player_id: &str, connected: bool) {
        self.engine.set_connected(player_id, connected);
    }

    /// Runs bot turns until a human has to act, the hand is over, or the game
    /// is finished. A conservative fallback prevents a stuck bout if a bot
    /// decision ever fails validation.
    pub fn run_bots(&mut self) {
        for _ in 0..600 {
            let Some(actor_id) = self.engine.current_actor_id() else {
                break;
            };
            if !self.engine.is_bot(&actor_id) {
                break;
            }
            let cfg = self
                .bot_configs
                .get(&actor_id)
                .cloned()
                .unwrap_or_else(|| BotConfig::for_difficulty(BotDifficulty::Medium, true, None));

            let decision = self.engine.decide_bot(&actor_id, &cfg);
            let mut ctx = match &decision {
                Ok(cmd) => self.engine.banter_context(&actor_id, cmd),
                Err(_) => self.engine.banter_context(
                    &actor_id,
                    &ClientCommand::DurakPass,
                ),
            };
            let mut applied_cmd: Option<ClientCommand> = None;
            if let Ok(cmd) = decision {
                if self.engine.apply_action(&actor_id, &cmd).is_ok() {
                    applied_cmd = Some(cmd);
                }
            }
            if applied_cmd.is_none() {
                let Some(fallback) = self.engine.fallback_bot_command(&actor_id) else {
                    break;
                };
                ctx = self.engine.banter_context(&actor_id, &fallback);
                if self.engine.apply_action(&actor_id, &fallback).is_err() {
                    break;
                }
                applied_cmd = Some(fallback);
            }
            if applied_cmd.is_some() {
                self.banter_action_seq += 1;
                self.maybe_banter(&actor_id, &ctx);
            }
        }
    }

    fn maybe_banter(&mut self, bot_id: &str, ctx: &BotSpeechContext) {
        let pool = banter_pool();
        let action_seq = self.banter_action_seq;
        let mut rng = rand::thread_rng();

        // Final events have their own "fool"/"finished" pools. They are
        // important enough to sometimes fire even during the speech cooldown.
        let final_key: Option<&'static str> = match &self.engine {
            GameEngine::Durak(e) => e
                .players
                .iter()
                .find(|p| p.id == bot_id)
                .and_then(|p| {
                    if p.finished {
                        Some("round_end_finished")
                    } else if e.phase == "finished" && e.loser_id.as_deref() == Some(bot_id) {
                        Some("round_end_fool")
                    } else {
                        None
                    }
                }),
            GameEngine::Poker(e) => {
                let Some(p) = e.players.iter().find(|p| p.id == bot_id) else {
                    return;
                };
                if e.phase == "finished" {
                    if p.stack == 0 {
                        Some("round_end_fool")
                    } else if e.winner_ids.iter().any(|id| id == bot_id) {
                        Some("round_end_finished")
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
        };
        let pagon = matches!(
            &self.engine,
            GameEngine::Durak(e) if e.pagon_by.iter().any(|id| id == bot_id)
        );

        let mut trigger: &'static str = ctx.trigger;
        let mut pool_key: &'static str = match trigger {
            "attack" => "attack",
            "defend" => "defend",
            "transfer" => "transfer",
            "take" => "take",
            _ => "pass",
        };
        if let Some(key) = final_key {
            if pagon {
                trigger = "pagon";
                pool_key = "pagon";
            } else {
                trigger = "round_end";
                pool_key = key;
            }
        } else {
            let state_cd = self
                .banter_states
                .get(bot_id)
                .map(|s| s.cooldown_until)
                .unwrap_or(0);
            // Short cooldown; even inside it a bot may still blurt something
            // out now and then, otherwise the table feels dead.
            if action_seq < state_cd && !rng.gen_bool(0.22) {
                return;
            }
            if ctx.used_trump && matches!(trigger, "attack" | "defend") && rng.gen_bool(0.45) {
                trigger = "trump_play";
                pool_key = "trump_play";
            } else if let GameEngine::Durak(e) = &self.engine {
                let low = e
                    .players
                    .iter()
                    .find(|p| p.id == bot_id)
                    .map(|p| !p.finished && (1..=2).contains(&p.hand.len()))
                    .unwrap_or(false);
                if low && trigger != "pass" && rng.gen_bool(0.6) {
                    trigger = "low_cards";
                    pool_key = "low_cards";
                }
            }
        }

        let probability = if final_key.is_some() {
            if pagon { 1.0 } else { 0.98 }
        } else {
            match pool_key {
                "transfer" | "take" => 0.92,
                "trump_play" | "low_cards" => 0.8,
                "pass" => 0.62,
                _ => 0.58,
            }
        };
        if !rng.gen_bool(probability) {
            return;
        }
        let Some(variants) = pool.get(pool_key) else {
            return;
        };
        if variants.is_empty() {
            return;
        }

        let state = self.banter_states.entry(bot_id.to_string()).or_default();
        let mut candidates: Vec<usize> = (0..variants.len())
            .filter(|i| !state.recent.contains(&format!("{pool_key}:{i}")))
            .collect();
        if candidates.is_empty() {
            state.recent.clear();
            candidates = (0..variants.len()).collect();
        }
        let idx = candidates[rng.gen_range(0..candidates.len())];
        state.recent.push_back(format!("{pool_key}:{idx}"));
        while state.recent.len() > 3 {
            state.recent.pop_front();
        }
        if final_key.is_none() {
            state.cooldown_until = action_seq + rng.gen_range(1..=3);
        }

        let variant = &variants[idx];
        let target_ru = ctx.target.clone().unwrap_or_else(|| "соперник".to_string());
        let target_en = ctx.target.clone().unwrap_or_else(|| "opponent".to_string());
        let text_ru = variant.ru.replace("{target}", &target_ru);
        let text_en = variant.en.replace("{target}", &target_en);
        self.banter_seq += 1;
        let line = BanterLine {
            id: self.banter_seq,
            bot_id: bot_id.to_string(),
            trigger: trigger.to_string(),
            text_ru,
            text_en,
        };
        self.engine.set_banter(Some(line));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::protocol::DurakRules;

    fn durak_config(max_players: u8, luck: u8) -> RoomConfig {
        RoomConfig {
            luck_percent: luck,
            durak_rules: Some(DurakRules {
                deck_size: 36,
                max_players,
                transferable: true,
                allow_draw: true,
            }),
            poker_rules: None,
        }
    }

    fn poker_config(max_players: u8, luck: u8) -> RoomConfig {
        RoomConfig {
            luck_percent: luck,
            durak_rules: None,
            poker_rules: Some(crate::net::protocol::PokerRules {
                starting_stack: 1000,
                small_blind: 10,
                max_players,
                blind_increase_every: 5,
            }),
        }
    }

    fn bot(difficulty: BotDifficulty) -> ClientCommand {
        ClientCommand::AddBot {
            difficulty,
            adaptive: Some(true),
            luck_jitter: None,
        }
    }

    #[test]
    fn lobby_capacity_bot_names_and_sanitizing() {
        let mut s = LocalSession::create(GameMode::Durak, "Хозяин".into(), durak_config(3, 99));
        s.apply_as("host", bot(BotDifficulty::Easy)).unwrap();
        s.apply_as("host", bot(BotDifficulty::Easy)).unwrap();
        let snap = s.snapshot();
        assert_eq!(snap.players.len(), 3);
        assert_eq!(snap.config.luck_percent, 15);
        assert!(snap.players.iter().any(|p| p.name == "Васян"));
        assert!(snap.players.iter().any(|p| p.name == "Васян 2"));
        assert!(s.apply_as("host", bot(BotDifficulty::Hard)).is_err());
        assert_eq!(s.snapshot().players.len(), 3);
        assert!(s.snapshot().my_hand.is_empty());
    }

    #[test]
    fn non_host_cannot_use_lobby_commands() {
        let mut s = LocalSession::create(GameMode::Durak, "Хозяин".into(), durak_config(3, 7));
        s.engine
            .add_player("guest".into(), "Гость".into(), false)
            .unwrap();
        assert!(s.apply_as("guest", bot(BotDifficulty::Hard)).is_err());
        assert!(s.apply_as("guest", ClientCommand::StartGame).is_err());
        assert_eq!(s.phase(), "lobby");
        // Two humans are enough for a game even without bots.
        s.apply_as("host", ClientCommand::StartGame).unwrap();
        assert_eq!(s.phase(), "playing");
    }

    #[test]
    fn local_durak_human_and_bots_play_to_finish_and_rematch() {
        for (round, diffs) in [
            (0, vec![BotDifficulty::Easy]),
            (1, vec![BotDifficulty::Medium, BotDifficulty::Easy]),
            (2, vec![BotDifficulty::Hard, BotDifficulty::Hard, BotDifficulty::Medium]),
        ] {
            let mut s = LocalSession::create(
                GameMode::Durak,
                "Хозяин".into(),
                durak_config((diffs.len() + 1) as u8, [0, 7, 15][round]),
            );
            for &d in &diffs {
                s.apply_as("host", bot(d)).unwrap();
            }
            s.apply_as("host", ClientCommand::StartGame).unwrap();
            let mut guard = 0;
            while s.phase() == "playing" {
                guard += 1;
                assert!(guard < 5000, "durak session did not finish");
                let actor = s.engine.current_actor_id().expect("human actor expected");
                assert_eq!(actor, "host", "bots must stop on the human's turn");
                let cmd = {
                    let GameEngine::Durak(e) = &s.engine else { unreachable!() };
                    let hand = e.players[e.player_index("host").unwrap()].hand.clone();
                    if e.turn_idx == e.defender_idx {
                        ClientCommand::DurakTake
                    } else if !e.table_pairs.is_empty()
                        && e.table_pairs.iter().all(|p| p.defense.is_some())
                    {
                        let ranks = e.table_ranks();
                        let slots_left = e.max_attack_slots().saturating_sub(e.table_pairs.len());
                        if slots_left > 0 {
                            if let Some(c) = hand.iter().find(|c| ranks.contains(&c.rank)) {
                                ClientCommand::DurakAttack { card_ids: vec![c.id.clone()] }
                            } else {
                                ClientCommand::DurakPass
                            }
                        } else {
                            ClientCommand::DurakPass
                        }
                    } else {
                        let c = hand.first().expect("non-empty human hand");
                        ClientCommand::DurakAttack { card_ids: vec![c.id.clone()] }
                    }
                };
                s.apply_as("host", cmd).unwrap();
            }
            assert!(s.phase() == "finished");
            let snap = s.snapshot();
            assert!(snap.loser_id.is_some());
            assert_eq!(snap.winner_ids.len(), diffs.len());
            s.apply_as("host", ClientCommand::Rematch).unwrap();
            assert_eq!(s.phase(), "playing");
            assert!(s.engine.current_actor_id().is_some());
        }
    }

    #[test]
    fn local_poker_human_and_bots_play_to_finish_and_rematch() {
        let mut s = LocalSession::create(GameMode::Poker, "Хозяин".into(), poker_config(4, 7));
        s.apply_as("host", bot(BotDifficulty::Easy)).unwrap();
        s.apply_as("host", bot(BotDifficulty::Medium)).unwrap();
        s.apply_as("host", bot(BotDifficulty::Hard)).unwrap();
        assert!(s.apply_as("host", bot(BotDifficulty::Hard)).is_err());
        s.apply_as("host", ClientCommand::StartGame).unwrap();
        let mut hands = 0;
        let mut guard = 0;
        while s.phase() != "finished" {
            guard += 1;
            assert!(guard < 10000, "poker session stuck in phase={}", s.phase());
            let before = s.snapshot();
            if before.phase != "playing" {
                let chips_at_rest: u64 = before.players.iter().map(|p| p.stack.unwrap_or(0)).sum();
                assert_eq!(
                    chips_at_rest, 4000,
                    "chips not conserved at hand boundary {:?}: stacks={:?} feed={:?}",
                    before.poker.as_ref().map(|p| p.hand_no),
                    before.players.iter().map(|p| (p.name.clone(), p.stack)).collect::<Vec<_>>(),
                    before.feed.iter().rev().take(10).map(|f| f.text.clone()).collect::<Vec<_>>()
                );
            }
            if s.phase() == "hand_over" {
                hands += 1;
                assert!(hands < 250, "too many hands");
                s.apply_as("host", ClientCommand::NextHand).unwrap();
                continue;
            }
            let actor = s.engine.current_actor_id().expect("human actor expected");
            assert_eq!(actor, "host", "bots must stop on the human's turn");
            let (action, amount) = {
                let snap = s.snapshot();
                let p = snap.poker.as_ref().unwrap();
                if p.can_check {
                    ("check".to_string(), None)
                } else {
                    ("call".to_string(), None)
                }
            };
            s.apply_as("host", ClientCommand::PokerAction { action, amount }).unwrap();
        }
        let snap = s.snapshot();
        assert_eq!(
            snap.winner_ids.len(),
            1,
            "phase={} stacks={:?} poker={:?} feed={:?}",
            s.phase(),
            snap.players.iter().map(|p| (p.name.clone(), p.stack, p.folded, p.all_in, p.current_bet)).collect::<Vec<_>>(),
            snap.poker.as_ref().map(|p| (p.hand_no, p.pot, p.hand_pot, p.street.clone(), p.hand_result.clone())),
            snap.feed.iter().rev().take(25).map(|f| f.text.clone()).collect::<Vec<_>>()
        );
        assert_eq!(
            snap.players.iter().map(|p| p.stack.unwrap_or(0)).sum::<u64>(),
            4000,
            "feed={:?} stacks={:?}",
            snap.feed.iter().rev().take(12).map(|f| f.text.clone()).collect::<Vec<_>>(),
            snap.players.iter().map(|p| (p.name.clone(), p.stack)).collect::<Vec<_>>()
        );
        s.apply_as("host", ClientCommand::Rematch).unwrap();
        let rematch = s.snapshot();
        assert_eq!(s.phase(), "playing");
        // A rematch immediately starts a fresh hand, so the blinds are
        // already in the pot rather than in the players' stacks.
        let stacks: u64 = rematch.players.iter().map(|p| p.stack.unwrap_or(0)).sum();
        let pot = rematch.poker.as_ref().map(|p| p.pot).unwrap_or(0);
        assert_eq!(stacks + pot, 4000);
        assert!(rematch.players.iter().all(|p| p.stack.unwrap_or(0) <= 1000));
    }

    #[test]
    fn next_hand_is_only_for_poker_and_only_when_hand_is_over() {
        let mut s = LocalSession::create(GameMode::Poker, "Хозяин".into(), poker_config(3, 0));
        s.apply_as("host", bot(BotDifficulty::Easy)).unwrap();
        assert!(s.apply_as("host", ClientCommand::NextHand).is_err());
        s.apply_as("host", ClientCommand::StartGame).unwrap();
        assert!(s.apply_as("host", ClientCommand::NextHand).is_err());
        assert_eq!(s.phase(), "playing");
    }

    #[test]
    fn banter_pool_has_bilingual_lines_for_every_trigger() {
        let pool = banter_pool();
        for key in [
            "attack", "defend", "transfer", "take", "pass", "pagon", "trump_play", "low_cards",
            "round_end_finished", "round_end_fool",
        ] {
            let variants = pool.get(key).unwrap_or_else(|| panic!("missing banter pool: {key}"));
            assert!(variants.len() >= 3, "{key} needs variety against repeats");
            for variant in variants {
                assert!(!variant.ru.trim().is_empty());
                assert!(!variant.en.trim().is_empty());
                assert_eq!(variant.ru.contains("{target}"), variant.en.contains("{target}"));
            }
        }
    }
}

pub struct SessionState {
    pub session: Mutex<Option<LocalSession>>,
}

impl Default for SessionState {
    fn default() -> Self {
        Self {
            session: Mutex::new(None),
        }
    }
}

impl LocalSession {
    /// Records a feed event on the active engine (used by network layer for
    /// join/leave notifications without exposing engine internals).
    pub fn push_system_event(&mut self, kind: FeedKind, text: impl Into<String>) {
        let text = text.into();
        match &mut self.engine {
            GameEngine::Durak(e) => e.push_feed(kind, text),
            GameEngine::Poker(e) => e.push_feed(kind, text),
        }
    }

    pub fn is_preflop(&self) -> bool {
        matches!(&self.engine, GameEngine::Poker(e) if e.street == STREET_PREFLOP)
    }
}
