use crate::card::*;
use std::cmp::Ordering;
use std::collections::VecDeque;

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

#[derive(Debug, Clone)]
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

#[derive(Debug, Clone)]
pub struct PlayerSeat {
	seat: u8,
	player: Player,
	alive: bool,
}

impl PlayerSeat {
	pub fn new(seat: u8, player: Player) -> PlayerSeat { PlayerSeat { seat, player, alive: true } }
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
pub struct GameRule {
	initial_stack: Chip,
	big_blind: Chip,
	small_blind: Chip,
}

impl Default for GameRule {
	fn default() -> GameRule {
		GameRule {
			initial_stack: Chip::from_value(1000u64),
			big_blind: Chip::from_value(10u64),
			small_blind: Chip::from_value(5u64),
		}
	}
}

#[derive(Debug)]
pub struct Round {
	rule: GameRule,
	deck: DeckCards,
	player_seats: VecDeque<PlayerSeat>,
	wandering_player_seats: Vec<PlayerSeat>,
	current_bet: Chip,
	current_raise: Chip,
}

impl Round {
	pub fn new(rule: GameRule) -> Round {
		Round {
			rule,
			deck: DeckCards::new(),
			player_seats: VecDeque::new(),
			wandering_player_seats: vec![],
			current_bet: Chip::ZERO,
			current_raise: Chip::ZERO,
		}
	}
	fn rotate(&mut self) { self.player_seats.rotate_left(1) }
	fn rotate_home(&mut self) { if self.player_seats.len() > 1 { while self.player_seats.front().unwrap() > self.player_seats.back().unwrap() { self.rotate(); } } }
	fn bet(&mut self, amount: Chip) {
		if amount == self.current_bet || amount >= self.current_bet + self.current_raise {
			match self.player_seats.front_mut().unwrap().player.bet(amount) {
				Short(amount) => {
					self.wandering_player_seats.push(self.player_seats.pop_front().unwrap());
					if amount >= self.current_bet + self.current_raise { (self.current_bet, self.current_raise) = (amount, amount - self.current_bet); }
					else if amount >= self.current_bet { self.current_bet = amount; }
				}
				Enough => {
					if amount >= self.current_bet + self.current_raise { (self.current_bet, self.current_raise) = (amount, amount - self.current_bet); }
				}
			}
		}
	}
	pub fn load_players(&mut self, player_stacks: Vec<Chip>) {
		self.player_seats = player_stacks.into_iter().enumerate().map(|(i, player_stack)| {
			let mut player = Player::new(player_stack);
			player.push_card(self.deck.draw().unwrap());
			player.push_card(self.deck.draw().unwrap());
			PlayerSeat::new(i.try_into().unwrap(), player)
		}).collect();
		self.rotate();
		self.bet(self.rule.small_blind);
		self.rotate();
		self.bet(self.rule.big_blind);
		self.rotate();
	}
}
