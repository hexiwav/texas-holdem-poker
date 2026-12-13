use crate::card::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Chip(u64);

impl Chip {
	pub const ZERO: Chip = Chip(0u64);
	pub fn to_value(&self) -> u64 { self.0 }
	pub fn from_value(value: u64) -> Chip { Chip(value) }
	pub fn add(&mut self, other: Chip) { self.0 += other.0 }
	pub fn take(&mut self, other: Chip) { self.0 -= other.0 }
}

pub enum PlayerBetResult {
	Short(Chip),
	Enough,
}

#[derive(Debug)]
pub struct Player {
	cards: PlayerCards,
	stack: Chip,
	commit: Chip,
}

impl Player {
	pub fn new(stack: Chip) -> Player {
		Player {
			cards: PlayerCards::new(),
			stack,
			commit: Chip::ZERO,
		}
	}
	pub fn push_card(&mut self, card: Card) { self.cards.push(card) }
	pub fn bet(&mut self, amount: Chip) {}
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct GameConfiguration {
	initial_stack: Chip,
	big_blind: Chip,
	small_blind: Chip,
}

#[derive(Debug)]
pub struct Round {
	configuration: GameConfiguration,
	deck: DeckCards,
}

impl Round {
	pub fn new(configuration: GameConfiguration) -> Round {
		Round {
			configuration,
			deck: DeckCards::new(),
		}
	}
}
