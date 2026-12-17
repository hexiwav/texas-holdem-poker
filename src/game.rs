use crate::card::*;
use itertools::Itertools;
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Chip(u64);

impl Chip {
	pub const ZERO: Chip = Chip(0u64);
	pub fn to_value(&self) -> u64 { self.0 }
	pub fn from_value(value: u64) -> Chip { Chip(value) }
}
impl Chip {
	fn divide(&self, devisor: usize, index: usize) -> Chip { Chip((self.0 + index as u64) / devisor as u64) }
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

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct GameRule {
	initial_stack: Chip,
	big_blind: Chip,
	small_blind: Chip,
}

impl GameRule {
	fn new() -> GameRule {
		GameRule {
			initial_stack: Chip::from_value(1000),
			big_blind: Chip::from_value(10),
			small_blind: Chip::from_value(5),
		}
	}
}

pub struct RoundPlayer {
	token: String,
	cards: Vec<Card>,
	stack: Chip,
	commitment: Chip,
	seat: usize,
}

impl RoundPlayer {
	pub fn new(token: String, stack: Chip, seat:usize) -> RoundPlayer {
		RoundPlayer {
			token,
			cards: Vec::new(),
			stack,
			commitment: Chip::ZERO,
			seat,
		}
	}
	pub fn push(&mut self, card: Card) { self.cards.push(card) }
	pub fn best_hand(&self) -> Option<Hand> { self.cards.iter().copied().combinations(5).map(|combination| Hand::new(combination.try_into().ok().unwrap())).max() }
	pub fn commit(&mut self, amount: Chip) -> Option<Chip> {
		let total = self.stack + self.commitment;
		if total > amount { (self.stack, self.commitment) = (total - amount, amount); None }
		else { (self.stack, self.commitment) = (Chip::ZERO, total); Some(total) }
	}
	pub fn settle(&mut self, amount: Chip) -> Chip {
		if self.commitment > amount { self.commitment -= amount; amount }
		else { let amount = self.commitment; self.commitment -= amount; amount }
	}
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RoundStage { Load, Flop, Turn, River, }
use RoundStage::*;

pub struct Round {
	rule: GameRule,
	deck: Deck,
	stage: RoundStage,
	active_players: VecDeque<RoundPlayer>,
	folded_players: Vec<RoundPlayer>,
	committed_players: Vec<RoundPlayer>,
	commitment: Chip,
	raise: Chip,
	step: usize,
}

impl Round {
	pub fn new(rule: GameRule) -> Round {
		Round {
			rule,
			deck: Deck::new(),
			stage: Load,
			active_players: VecDeque::new(),
			folded_players: Vec::new(),
			committed_players: Vec::new(),
			commitment: Chip::ZERO,
			raise: Chip::ZERO,
			step: 0,
		}
	}
	fn rotate(&mut self) { self.step += 1; self.active_players.rotate_left(1) }
	fn rotate_home(&mut self) { while self.active_players.front().unwrap().seat > self.active_players.back().unwrap().seat { self.rotate() } }
	fn deal(&mut self) { let card = self.deck.draw().unwrap(); for player in &mut self.active_players { player.push(card) } for player in &mut self.committed_players { player.push(card) } }
	pub fn load(&mut self, players: Vec<GamePlayer>) {
		self.active_players = players.into_iter().enumerate().map(|(index, player)| {
			let mut player = RoundPlayer::new(player.token, player.stack, index);
			player.push(self.deck.draw().unwrap());
			player.push(self.deck.draw().unwrap());
			player
		}).collect();
		self.stage = Load;
		self.rotate();
		self.commit(self.rule.small_blind);
		self.commit(self.rule.big_blind);
		self.raise = self.rule.big_blind;
		self.step = 0;
	}
	pub fn commit(&mut self, amount: Chip) {
		if amount == self.commitment || amount >= self.commitment + self.raise {
			match self.active_players.front_mut().unwrap().commit(amount) {
				Some(amount) => {
					self.committed_players.push(self.active_players.pop_front().unwrap());
					if amount >= self.commitment + self.raise { (self.commitment, self.raise) = (amount, amount - self.commitment); }
					else if amount >= self.commitment { self.commitment = amount; }
				},
				None => {
					self.rotate();
					if amount >= self.commitment + self.raise { (self.commitment, self.raise) = (amount, amount - self.commitment); }
				},
			}
		}
	}
	pub fn fold(&mut self) {
		let mut player = self.active_players.pop_front().unwrap();
		player.cards = Vec::new();
		self.folded_players.push(player);
	}
	pub fn end(&mut self) -> bool {
		while self.active_players.len() <= 1 || (self.step >= self.active_players.len() && self.active_players.front().unwrap().commitment == self.commitment) {
			match self.stage {
				Load => { self.deal(); self.deal(); self.deal(); self.rotate_home(); self.stage = Flop; }
				Flop => { self.deal(); self.rotate_home(); self.stage = Turn; }
				Turn => { self.deal(); self.rotate_home(); self.stage = River; }
				River => { return true; }
			}
		}
		false
	}
	pub fn settle(self) -> Vec<GamePlayer> {
		let mut players = Vec::new();
		players.extend(self.active_players.into_iter());
		players.extend(self.committed_players.into_iter());
		players.extend(self.folded_players.into_iter());
		players.sort_unstable_by_key(|player| player.seat);
		for index in 0..players.len() { players[index].seat = index }
		let player_best_hands: Vec<Hand> = players.iter().map(|player| player.best_hand().unwrap()).collect();
		players.sort_unstable_by_key(|player| (std::cmp::Reverse(player_best_hands[player.seat]), player.commitment, std::cmp::Reverse(player.seat)));
		let mut group_tail = 0;
		for index in 0..players.len() {
			while group_tail < players.len() && player_best_hands[players[index].seat] == player_best_hands[players[group_tail].seat] { group_tail += 1 }
			let amount = players[index].commitment;
			let chip = players.iter_mut().fold(Chip::ZERO, |chip, player| { player.settle(amount) });
			let group_len = group_tail - index;
			for group_index in 0..group_len { players[index + group_index].stack += chip.divide(group_len, group_index) }
		}
		players.sort_unstable_by_key(|player| player.seat);
		players.into_iter().map(|player| GamePlayer { token: player.token, stack: player.stack, }).collect()
	}
}

pub struct GamePlayer {
	token: String,
	stack: Chip,
}

impl GamePlayer {
	pub fn new(token: String, stack: Chip) -> GamePlayer { GamePlayer { token, stack, } }
}



/*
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
	pub fn commit(&mut self, amount: Chip) -> PlayerBetResult { let total = self.stack + self.commitment; if total > amount { (self.stack, self.commitment) = (total - amount, amount); Enough } else { (self.stack, self.commitment) = (Chip::ZERO, total); Short(total) } }
}

#[derive(Debug, Clone)]
pub struct PlayerSeat {
	seat: usize,
	player: Player,
	active: bool,
}

impl PlayerSeat {
	pub fn new(seat: usize, player: Player) -> PlayerSeat { PlayerSeat { seat, player, active: true } }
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
	deck: Deck,
	player_seats: VecDeque<PlayerSeat>,
	wandering_player_seats: Vec<PlayerSeat>,
	commitment: Chip,
	raise: Chip,
}

impl Round {
	pub fn new(rule: GameRule) -> Round {
		Round {
			rule,
			deck: Deck::new(),
			player_seats: VecDeque::new(),
			wandering_player_seats: vec![],
			commitment: Chip::ZERO,
			raise: Chip::ZERO,
		}
	}
	fn rotate(&mut self) { self.player_seats.rotate_left(1) }
	fn rotate_home(&mut self) { if self.player_seats.len() > 1 { while self.player_seats.front().unwrap() > self.player_seats.back().unwrap() { self.rotate(); } } }
	fn commit(&mut self, amount: Chip) {
		if amount == self.commitment || amount >= self.commitment + self.raise {
			match self.player_seats.front_mut().unwrap().player.commit(amount) {
				Short(amount) => {
					self.wandering_player_seats.push(self.player_seats.pop_front().unwrap());
					if amount >= self.commitment + self.raise { (self.commitment, self.raise) = (amount, amount - self.commitment); }
					else if amount >= self.commitment { self.commitment = amount; }
				},
				Enough => {
					if amount >= self.commitment + self.raise { (self.commitment, self.raise) = (amount, amount - self.commitment); }
				},
			}
		}
	}
	pub fn load_player_stacks(&mut self, player_stacks: Vec<Chip>) {
		self.player_seats = player_stacks.into_iter().enumerate().map(|(index, stack)| {
			let mut player = Player::new(stack);
			player.push_card(self.deck.draw().unwrap());
			player.push_card(self.deck.draw().unwrap());
			PlayerSeat::new(index, player)
		}).collect();
		self.rotate();
		self.commit(self.rule.small_blind);
		self.rotate();
		self.commit(self.rule.big_blind);
		self.rotate();
		self.raise = self.rule.big_blind;
	}
}
*/
