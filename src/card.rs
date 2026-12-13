use std::cmp::Ordering;
use itertools::Itertools;
use rand::seq::SliceRandom;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Suit { Club, Diamond, Heart, Spade, }
use Suit::*;

impl Suit {
	pub const ALL: [Suit; 4] = [ Club, Diamond, Heart, Spade, ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankError { OutOfRange, }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Rank { Two, Three, Four, Five, Six, Seven, Eight, Nine, Ten, Jack, Queen, King, Ace, }
use Rank::*;

impl Rank {
	pub const ALL: [Rank; 13] = [ Two, Three, Four, Five, Six, Seven, Eight, Nine, Ten, Jack, Queen, King, Ace, ];
	pub fn to_value(&self) -> u8 { match self { Two => 2, Three => 3, Four => 4, Five => 5, Six => 6, Seven => 7, Eight => 8, Nine => 9, Ten => 10, Jack => 11, Queen => 12, King => 13, Ace => 14 } }
	pub fn from_value(value: u8) -> Result<Rank, RankError> { match value { 2 => Ok(Two), 3 => Ok(Three), 4 => Ok(Four), 5 => Ok(Five), 6 => Ok(Six), 7 => Ok(Seven), 8 => Ok(Eight), 9 => Ok(Nine), 10 => Ok(Ten), 11 => Ok(Jack), 12 => Ok(Queen), 13 => Ok(King), 14 => Ok(Ace), _ => Err(RankError::OutOfRange) } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Card { suit: Suit, rank: Rank, }

impl Card {
	pub fn new(suit: Suit, rank: Rank) -> Card { Card { suit, rank } }
}
impl PartialOrd for Card {
	fn partial_cmp(&self, other: &Card) -> Option<Ordering> { if self.rank == other.rank { if self.suit == other.suit { Some(Ordering::Equal) } else { None } } else { Some(self.rank.cmp(&other.rank)) } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum HandCategory { HighCard, OnePair, TwoPair, ThreeOfKind, Straight, Flush, FullHouse, FourOfKind, StraightFlush, }
use HandCategory::*;

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct HandCards { category: HandCategory, cards: [Card; 5], }

impl HandCards {
	pub fn get_ranks(&self) -> [Rank; 5] { self.cards.map(|card| card.rank) }
	pub fn new(mut cards: [Card; 5]) -> HandCards {
		cards.sort_unstable_by_key(|card| std::cmp::Reverse(card.rank));
		let straight = cards.windows(2).all(|pair| pair[0].rank.to_value() - pair[1].rank.to_value() == 1) || if cards.map(|card| card.rank) == [ Ace, Five, Four, Three, Two, ] { cards = [ 1, 2, 3, 4, 0, ].map(|i| cards[i]); true } else { false };
		let flush = cards.windows(2).all(|pair| pair[0].suit == pair[1].suit);
		match cards.windows(2).enumerate().fold(0u8, |current, (i, card_pair)| current | if card_pair[0].rank == card_pair[1].rank { 1u8 << i } else { 0 }) {
			0u8 => if straight {
				if flush {
					HandCards { category: StraightFlush, cards, }
				}
				else {
					HandCards { category: Straight, cards, }
				}
			}
			else {
				if flush {
					HandCards { category: Flush, cards, }
				}
				else {
					HandCards { category: HighCard, cards, }
				}
			},
			1u8 => HandCards { category: OnePair, cards, },
			2u8 => HandCards { category: OnePair, cards: [ 1, 2, 0, 3, 4, ].map(|i| cards[i]), },
			3u8 => HandCards { category: ThreeOfKind, cards, },
			4u8 => HandCards { category: OnePair, cards: [ 2, 3, 0, 1, 4, ].map(|i| cards[i]), },
			5u8 => HandCards { category: TwoPair, cards, },
			6u8 => HandCards { category: ThreeOfKind, cards: [ 1, 2, 3, 0, 4, ].map(|i| cards[i]), },
			7u8 => HandCards { category: FourOfKind, cards, },
			8u8 => HandCards { category: OnePair, cards: [ 3, 4, 0, 1, 2, ].map(|i| cards[i]), },
			9u8 => HandCards { category: TwoPair, cards: [ 0, 1, 3, 4, 2, ].map(|i| cards[i]), },
			10u8 => HandCards { category: TwoPair, cards: [ 1, 2, 3, 4, 0, ].map(|i| cards[i]), },
			11u8 => HandCards { category: FullHouse, cards, },
			12u8 => HandCards { category: ThreeOfKind, cards: [ 2, 3, 4, 0, 1, ].map(|i| cards[i]), },
			13u8 => HandCards { category: FullHouse, cards: [ 2, 3, 4, 0, 1, ].map(|i| cards[i]), },
			14u8 => HandCards { category: FourOfKind, cards: [ 1, 2, 3, 4, 0, ].map(|i| cards[i]), },
			_ => unreachable!(),
		}
	}
}
impl PartialEq for HandCards {
	fn eq(&self, other: &HandCards) -> bool { self.category == other.category && self.get_ranks() == other.get_ranks() }
}
impl Eq for HandCards {}
impl PartialOrd for HandCards {
	fn partial_cmp(&self, other: &HandCards) -> Option<Ordering> { Some(self.cmp(other)) }
}
impl Ord for HandCards {
	fn cmp(&self, other: &HandCards) -> Ordering { self.category.cmp(&other.category).then_with(|| self.get_ranks().cmp(&other.get_ranks())) }
}

#[derive(Debug)]
pub struct DeckCards { cards: Vec<Card>, }

impl DeckCards {
	pub fn new() -> DeckCards {
		let mut cards = vec![];
		for &suit in &Suit::ALL { for &rank in &Rank::ALL { cards.push(Card::new(suit, rank)); } }
		cards.shuffle(&mut rand::rng());
		DeckCards{ cards, }
	}
	pub fn draw(&mut self) -> Option<Card> { self.cards.pop() }
}

#[derive(Debug, Clone)]
pub struct PlayerCards { cards: Vec<Card>, }

impl PlayerCards {
	pub fn new() -> PlayerCards { PlayerCards { cards: vec![] } }
	pub fn push(&mut self, card: Card) { self.cards.push(card) }
	pub fn best_hand_cards(&self) -> Option<HandCards> {
		self.cards.iter().copied().combinations(5).map(|combo| HandCards::new(combo.try_into().unwrap())).max()
	}
}
