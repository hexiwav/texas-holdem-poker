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
	pub fn to_value(&self) -> usize { match self { Two => 2, Three => 3, Four => 4, Five => 5, Six => 6, Seven => 7, Eight => 8, Nine => 9, Ten => 10, Jack => 11, Queen => 12, King => 13, Ace => 14, } }
	pub fn from_value(value: usize) -> Result<Rank, RankError> { match value { 2 => Ok(Two), 3 => Ok(Three), 4 => Ok(Four), 5 => Ok(Five), 6 => Ok(Six), 7 => Ok(Seven), 8 => Ok(Eight), 9 => Ok(Nine), 10 => Ok(Ten), 11 => Ok(Jack), 12 => Ok(Queen), 13 => Ok(King), 14 => Ok(Ace), _ => Err(RankError::OutOfRange), } }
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
pub enum HandCategory { HighCard, OnePair, TwoPair, ThreeOfAKind, Straight, Flush, FullHouse, FourOfAKind, StraightFlush, }
use HandCategory::*;

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Hand { category: HandCategory, cards: [Card; 5], }

impl Hand {
	pub fn ranks(&self) -> [Rank; 5] { self.cards.map(|card| card.rank) }
	pub fn new(mut cards: [Card; 5]) -> Hand {
		cards.sort_unstable_by_key(|card| std::cmp::Reverse(card.rank));
		let straight = cards.windows(2).all(|pair| pair[0].rank.to_value() - pair[1].rank.to_value() == 1) || if cards.map(|card| card.rank) == [ Ace, Five, Four, Three, Two, ] { cards = [ 1, 2, 3, 4, 0, ].map(|index| cards[index]); true } else { false };
		let flush = cards.windows(2).all(|pair| pair[0].suit == pair[1].suit);
		match cards.windows(2).enumerate().fold(0, |pattern, (index, pair)| pattern | if pair[0].rank == pair[1].rank { 1 << index } else { 0 }) {
			0 => if straight {
				if flush {
					Hand { category: StraightFlush, cards, }
				}
				else {
					Hand { category: Straight, cards, }
				}
			}
			else {
				if flush {
					Hand { category: Flush, cards, }
				}
				else {
					Hand { category: HighCard, cards, }
				}
			},
			1 => Hand { category: OnePair, cards, },
			2 => Hand { category: OnePair, cards: [ 1, 2, 0, 3, 4, ].map(|index| cards[index]), },
			3 => Hand { category: ThreeOfAKind, cards, },
			4 => Hand { category: OnePair, cards: [ 2, 3, 0, 1, 4, ].map(|index| cards[index]), },
			5 => Hand { category: TwoPair, cards, },
			6 => Hand { category: ThreeOfAKind, cards: [ 1, 2, 3, 0, 4, ].map(|index| cards[index]), },
			7 => Hand { category: FourOfAKind, cards, },
			8 => Hand { category: OnePair, cards: [ 3, 4, 0, 1, 2, ].map(|index| cards[index]), },
			9 => Hand { category: TwoPair, cards: [ 0, 1, 3, 4, 2, ].map(|index| cards[index]), },
			10 => Hand { category: TwoPair, cards: [ 1, 2, 3, 4, 0, ].map(|index| cards[index]), },
			11 => Hand { category: FullHouse, cards, },
			12 => Hand { category: ThreeOfAKind, cards: [ 2, 3, 4, 0, 1, ].map(|index| cards[index]), },
			13 => Hand { category: FullHouse, cards: [ 2, 3, 4, 0, 1, ].map(|index| cards[index]), },
			14 => Hand { category: FourOfAKind, cards: [ 1, 2, 3, 4, 0, ].map(|index| cards[index]), },
			_ => unreachable!(),
		}
	}
}
impl PartialEq for Hand {
	fn eq(&self, other: &Hand) -> bool { self.category == other.category && self.ranks() == other.ranks() }
}
impl Eq for Hand {}
impl PartialOrd for Hand {
	fn partial_cmp(&self, other: &Hand) -> Option<Ordering> { Some(self.cmp(other)) }
}
impl Ord for Hand {
	fn cmp(&self, other: &Hand) -> Ordering { self.category.cmp(&other.category).then_with(|| self.ranks().cmp(&other.ranks())) }
}

#[derive(Debug)]
pub struct Deck { cards: Vec<Card>, }

impl Deck {
	pub fn new() -> Deck {
		let mut cards = vec![];
		for &suit in &Suit::ALL { for &rank in &Rank::ALL { cards.push(Card::new(suit, rank)); } }
		cards.shuffle(&mut rand::rng());
		Deck{ cards, }
	}
	pub fn draw(&mut self) -> Option<Card> { self.cards.pop() }
}

#[derive(Debug, Clone)]
pub struct PlayerCards { cards: Vec<Card>, }

impl PlayerCards {
	pub fn new() -> PlayerCards { PlayerCards { cards: vec![] } }
	pub fn push(&mut self, card: Card) { self.cards.push(card) }
	pub fn best_hand(&self) -> Option<Hand> {
		self.cards.iter().copied().combinations(5).map(|combination| Hand::new(combination.try_into().unwrap())).max()
	}
}
