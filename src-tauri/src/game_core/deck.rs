use rand::seq::SliceRandom;
use rand::thread_rng;

use crate::net::protocol::{Card, Suit};

pub const ALL_SUITS: [Suit; 4] = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];

pub fn suit_code(suit: Suit) -> &'static str {
    suit.code()
}

pub fn rank_code(rank: u8) -> String {
    crate::net::protocol::rank_label(rank)
}

pub fn min_rank_for_deck(deck_size: u8) -> u8 {
    match deck_size {
        24 => 9,
        52 => 2,
        _ => 6,
    }
}

/// Builds a standard Durak deck. The returned vector is shuffled; the first
/// element is treated as the bottom card (the future trump card).
pub fn build_deck(deck_size: u8) -> Vec<Card> {
    let min_rank = min_rank_for_deck(deck_size);
    let mut cards = Vec::with_capacity(deck_size as usize);
    for suit in ALL_SUITS {
        for rank in min_rank..=14 {
            cards.push(Card::normal(suit, rank));
        }
    }
    cards.shuffle(&mut thread_rng());
    cards
}

/// A full 52-card deck for Texas Hold'em.
pub fn build_poker_deck() -> Vec<Card> {
    let mut cards = Vec::with_capacity(52);
    for suit in ALL_SUITS {
        for rank in 2..=14 {
            cards.push(Card::normal(suit, rank));
        }
    }
    cards.shuffle(&mut thread_rng());
    cards
}

/// Checks whether `defender` beats `attack` under the given trump suit.
/// A lucky Joker beats every ordinary card; only a Joker can beat a Joker.
pub fn card_beats(attack: &Card, defender: &Card, trump: Suit) -> bool {
    if defender.joker {
        return true;
    }
    if attack.joker {
        return false;
    }
    if attack.rank == defender.rank && attack.suit == defender.suit {
        return false;
    }
    if defender.suit == attack.suit {
        defender.rank > attack.rank
    } else {
        defender.suit == trump && attack.suit != trump
    }
}

pub fn rank_name(rank: u8) -> &'static str {
    match rank {
        2 => "двойка",
        3 => "тройка",
        4 => "четвёрка",
        5 => "пятёрка",
        6 => "шестёрка",
        7 => "семёрка",
        8 => "восьмёрка",
        9 => "девятка",
        10 => "десятка",
        11 => "валет",
        12 => "дама",
        13 => "король",
        14 => "туз",
        _ => "джокер",
    }
}
