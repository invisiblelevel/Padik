use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GameMode {
    Durak,
    Poker,
}

impl GameMode {
    pub fn title(&self) -> &'static str {
        match self {
            GameMode::Durak => "Дурак",
            GameMode::Poker => "Техасский холдем",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

impl Suit {
    pub fn symbol(&self) -> &'static str {
        match self {
            Suit::Clubs => "♣",
            Suit::Diamonds => "♦",
            Suit::Hearts => "♥",
            Suit::Spades => "♠",
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Suit::Clubs => "c",
            Suit::Diamonds => "d",
            Suit::Hearts => "h",
            Suit::Spades => "s",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Card {
    pub id: String,
    pub suit: Suit,
    pub rank: u8,
    #[serde(default)]
    pub joker: bool,
}

impl Card {
    pub fn normal(suit: Suit, rank: u8) -> Self {
        Self {
            id: format!("{}{}", rank_label(rank), suit.code()),
            suit,
            rank,
            joker: false,
        }
    }

    pub fn joker() -> Self {
        Self {
            id: "JOKER".to_string(),
            suit: Suit::Spades,
            rank: 15,
            joker: true,
        }
    }

    pub fn label(&self) -> String {
        if self.joker {
            "Джокер".to_string()
        } else {
            format!("{}{}", rank_label(self.rank), self.suit.symbol())
        }
    }
}

pub fn rank_label(rank: u8) -> String {
    match rank {
        11 => "J".to_string(),
        12 => "Q".to_string(),
        13 => "K".to_string(),
        14 => "A".to_string(),
        15 => "JOKER".to_string(),
        _ => rank.to_string(),
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BotDifficulty {
    Easy,
    Medium,
    Hard,
}

impl BotDifficulty {
    pub fn label(&self) -> &'static str {
        match self {
            BotDifficulty::Easy => "Васян",
            BotDifficulty::Medium => "Серёга",
            BotDifficulty::Hard => "Мастер",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BotConfig {
    pub difficulty: BotDifficulty,
    pub adaptive: bool,
    pub luck_jitter: f32,
    pub bluff_bias: f32,
}

impl BotConfig {
    pub fn for_difficulty(
        difficulty: BotDifficulty,
        adaptive: bool,
        luck_jitter: Option<f32>,
    ) -> Self {
        let (jitter, bluff) = match difficulty {
            BotDifficulty::Easy => (0.24, 0.06),
            BotDifficulty::Medium => (0.12, 0.12),
            BotDifficulty::Hard => (0.045, 0.17),
        };
        Self {
            difficulty,
            adaptive,
            luck_jitter: luck_jitter.unwrap_or(jitter).clamp(0.0, 0.35),
            bluff_bias: bluff,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DurakRules {
    pub deck_size: u8,
    pub max_players: u8,
    pub transferable: bool,
    pub allow_draw: bool,
}

impl Default for DurakRules {
    fn default() -> Self {
        Self {
            deck_size: 36,
            max_players: 4,
            transferable: true,
            allow_draw: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokerRules {
    pub starting_stack: u64,
    pub small_blind: u64,
    pub max_players: u8,
    pub blind_increase_every: u32,
}

impl Default for PokerRules {
    fn default() -> Self {
        Self {
            starting_stack: 1000,
            small_blind: 10,
            max_players: 4,
            blind_increase_every: 8,
        }
    }
}

pub fn default_luck_percent() -> u8 {
    7
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomConfig {
    #[serde(default = "default_luck_percent")]
    pub luck_percent: u8,
    #[serde(default)]
    pub durak_rules: Option<DurakRules>,
    #[serde(default)]
    pub poker_rules: Option<PokerRules>,
}

impl Default for RoomConfig {
    fn default() -> Self {
        Self {
            luck_percent: default_luck_percent(),
            durak_rules: None,
            poker_rules: None,
        }
    }
}

impl RoomConfig {
    pub fn sanitized(mut self) -> Self {
        self.luck_percent = self.luck_percent.min(15);
        if let Some(ref mut d) = self.durak_rules {
            d.deck_size = match d.deck_size {
                24 | 36 | 52 => d.deck_size,
                _ => 36,
            };
            d.max_players = d.max_players.clamp(2, 6);
        }
        if let Some(ref mut p) = self.poker_rules {
            p.max_players = p.max_players.clamp(2, 6);
            p.starting_stack = p.starting_stack.clamp(200, 100_000);
            p.small_blind = p.small_blind.clamp(5, 5_000).min(p.starting_stack / 2);
            p.blind_increase_every = p.blind_increase_every.clamp(3, 30);
        }
        self
    }

    pub fn durak(&self) -> DurakRules {
        self.durak_rules.clone().unwrap_or_default()
    }

    pub fn poker(&self) -> PokerRules {
        self.poker_rules.clone().unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FeedKind {
    Info,
    Action,
    Luck,
    Win,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedEntry {
    pub id: u64,
    pub text: String,
    pub kind: FeedKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientCommand {
    AddBot {
        difficulty: BotDifficulty,
        #[serde(default)]
        adaptive: Option<bool>,
        #[serde(rename = "luckJitter", alias = "luck_jitter", default)]
        luck_jitter: Option<f32>,
    },
    StartGame,
    Rematch,
    NextHand,
    #[serde(rename = "durak_attack", alias = "durakAttack")]
    DurakAttack {
        #[serde(rename = "cardIds", alias = "card_ids")]
        card_ids: Vec<String>,
    },
    #[serde(rename = "durak_defend", alias = "durakDefend")]
    DurakDefend {
        #[serde(rename = "pairIndex", alias = "pair_index")]
        pair_index: usize,
        #[serde(rename = "cardId", alias = "card_id")]
        card_id: String,
    },
    #[serde(rename = "durak_transfer")]
    DurakTransfer {
        #[serde(rename = "cardId", alias = "card_id")]
        card_id: String,
    },
    #[serde(rename = "durak_pass")]
    DurakPass,
    #[serde(rename = "durak_take")]
    DurakTake,
    #[serde(rename = "poker_action", alias = "pokerAction")]
    PokerAction {
        action: String,
        #[serde(default)]
        amount: Option<u64>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TablePair {
    pub attack: Card,
    pub defense: Option<Card>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerPublic {
    pub id: String,
    pub name: String,
    pub is_bot: bool,
    pub connected: bool,
    pub card_count: usize,
    pub stack: Option<u64>,
    #[serde(default)]
    pub current_bet: u64,
    #[serde(default)]
    pub folded: bool,
    #[serde(default)]
    pub all_in: bool,
    #[serde(default)]
    pub is_dealer: bool,
    #[serde(default)]
    pub is_small_blind: bool,
    #[serde(default)]
    pub is_big_blind: bool,
    #[serde(default)]
    pub last_action: Option<String>,
    #[serde(default)]
    pub eliminated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokerPublic {
    pub street: String,
    pub community: Vec<Card>,
    pub pot: u64,
    pub current_bet: u64,
    pub min_raise: u64,
    pub dealer_id: Option<String>,
    pub small_blind: u64,
    pub big_blind: u64,
    pub hand_no: u32,
    pub to_call: u64,
    pub can_check: bool,
    pub min_raise_to: u64,
    pub max_raise_to: u64,
    pub hand_result: Option<String>,
    #[serde(default)]
    pub hand_result_en: Option<String>,
    pub hand_winners: Vec<String>,
    pub hand_pot: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevealedHand {
    pub player_id: String,
    pub cards: Vec<Card>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanterLine {
    pub id: u64,
    pub bot_id: String,
    pub trigger: String,
    pub text_ru: String,
    pub text_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSnapshot {
    pub room_id: String,
    pub mode: GameMode,
    pub phase: String,
    pub viewer_id: String,
    pub config: RoomConfig,
    pub trump: Option<Suit>,
    pub trump_card: Option<Card>,
    pub deck_count: usize,
    pub attacker_id: Option<String>,
    pub defender_id: Option<String>,
    pub turn_id: Option<String>,
    pub passed_ids: Vec<String>,
    pub table_pairs: Vec<TablePair>,
    pub players: Vec<PlayerPublic>,
    pub my_hand: Vec<Card>,
    pub winner_ids: Vec<String>,
    pub loser_id: Option<String>,
    pub last_event: Option<String>,
    pub feed: Vec<FeedEntry>,
    pub poker: Option<PokerPublic>,
    pub revealed_hands: Vec<RevealedHand>,
    pub lucky_ids: Vec<String>,
    #[serde(default)]
    pub banter: Option<BanterLine>,
    /// Durak only: players who left the game with a six as their last card.
    #[serde(default)]
    pub pagon_by: Vec<String>,
    /// Durak only: how many attack slots this bout has left.
    #[serde(default)]
    pub max_attack_slots: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientPacket {
    Hello {
        name: String,
        #[serde(default)]
        reconnect_token: Option<String>,
    },
    Action {
        action: ClientCommand,
    },
    Ping,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerPacket {
    Welcome {
        #[serde(rename = "playerId")]
        player_id: String,
        #[serde(rename = "reconnectToken")]
        reconnect_token: String,
        snapshot: GameSnapshot,
    },
    Snapshot {
        snapshot: GameSnapshot,
    },
    Error {
        message: String,
    },
    Pong,
    Closed {
        reason: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanInfo {
    pub host_id: String,
    pub room_id: String,
    pub port: u16,
    pub addresses: Vec<String>,
    pub primary_address: String,
    pub mode: GameMode,
}
