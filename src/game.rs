use crate::card::*;
use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Chip(u64);

impl Chip {
	pub const ZERO: Chip = Chip(0u64);
	pub fn to_value(&self) -> u64 { self.0 }
	pub fn from_value(value: u64) -> Chip { Chip(value) }
}
impl std::ops::Add for Chip {
	type Output = Chip;
	fn add(self, other: Chip) -> Chip { Chip(self.0 + other.0) }
}
impl std::ops::AddAssign for Chip {
	fn add_assign(&mut self, other: Chip) { self.0 += other.0 }
}
impl std::ops::Sub for Chip {
	type Output = Chip;
	fn sub(self, other: Chip) -> Chip { Chip(self.0 - other.0) }
}
impl std::ops::SubAssign for Chip {
	fn sub_assign(&mut self, other: Chip) { self.0 -= other.0 }
}

pub enum PlayerBetResult {
	Short(Chip),
	Enough,
}
use PlayerBetResult::*;

#[derive(Debug)]
pub struct Player {
	cards: PlayerCards,
	stack: Chip,
	commitment: Chip,
}

impl Player {
	pub fn new(stack: Chip) -> Player {
		Player {
			cards: PlayerCards::new(),
			stack,
			commitment: Chip::ZERO,
		}
	}
	pub fn push_card(&mut self, card: Card) { self.cards.push(card) }
	pub fn bet(&mut self, amount: Chip) -> PlayerBetResult { let total = self.stack + self.commitment; if total > amount { (self.stack, self.commitment) = (total - amount, amount); Enough } else { (self.stack, self.commitment) = (Chip::ZERO, total); Short(total) } }
}

#[derive(Debug)]
pub struct PlayerSeat {
	seat: u8,
	player: Player,
}

impl PlayerSeat {
	pub fn new(seat: u8, player: Player) -> PlayerSeat { PlayerSeat { seat, player } }
}
impl PartialEq for PlayerSeat {
	fn eq(&self, other: &PlayerSeat) -> bool { self.seat.eq(&other.seat) }
}
impl Eq for PlayerSeat {}
impl PartialOrd for PlayerSeat {
	fn partial_cmp(&self, other: &PlayerSeat) -> Option<Ordering> { Some(self.cmp(&other)) }
}
impl Ord for PlayerSeat {
	fn cmp(&self, other: &PlayerSeat) -> Ordering { self.seat.cmp(&other.seat) }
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
	player_seats: Vec<PlayerSeat>,
}

impl Round {
	pub fn new(configuration: GameConfiguration) -> Round {
		Round {
			configuration,
			deck: DeckCards::new(),
			player_seats: vec![]
		}
	}
}
