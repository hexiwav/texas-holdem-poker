use crate::card::*;
use crate::room::*;
use itertools::Itertools;
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Chip(u64);

impl Chip {
	pub const ZERO: Chip = Chip(0u64);
	pub fn to_value(&self) -> u64 { self.0 }
	pub fn from_value(value: u64) -> Chip { Chip(value) }
	pub fn divide(&self, devisor: usize, index: usize) -> Chip { Chip((self.0 + index as u64) / devisor as u64) }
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
	token: Token,
	cards: Vec<Card>,
	stack: Chip,
	commitment: Chip,
	seat: usize,
}

impl RoundPlayer {
	pub fn new(token: Token, stack: Chip, seat: usize) -> RoundPlayer {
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
	pub fn get_hole_cards(&self) -> Vec<Card> { self.cards[..2].to_vec() }
	pub fn get_community_cards(&self) -> Vec<Card> { self.cards[2..].to_vec() }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RoundStage { Load, Flop, Turn, River, }
use RoundStage::*;

pub struct Round {
	rule: GameRule,
	deck: Deck,
	stage: RoundStage,
	active_players: VecDeque<RoundPlayer>,
	committed_players: Vec<RoundPlayer>,
	folded_players: Vec<RoundPlayer>,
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
			committed_players: Vec::new(),
			folded_players: Vec::new(),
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
			let chip = players.iter_mut().fold(Chip::ZERO, |chip, player| { chip + player.settle(amount) });
			let group_len = group_tail - index;
			for group_index in 0..group_len { players[index + group_index].stack += chip.divide(group_len, group_index) }
		}
		players.sort_unstable_by_key(|player| player.seat);
		players.into_iter().map(|player| GamePlayer { token: player.token, stack: player.stack, }).collect()
	}
}

pub struct GamePlayer {
	token: Token,
	stack: Chip,
}

impl GamePlayer {
	pub fn new(token: Token, stack: Chip) -> GamePlayer { GamePlayer { token, stack, } }
}

pub struct Game {
	rule: GameRule,
	round: Round,
	step: usize,
	button: Option<Token>,
}

impl Game {
	pub fn new(rule: GameRule) -> Game { Game { rule, round: Round::new(rule), step: 0, button: None } }
	pub fn load(&mut self, tokens: Vec<Token>) {
		if tokens.len() > 1 {
			self.button = Some(tokens[0]);
			self.round.load(tokens.into_iter().map(|token| GamePlayer { token, stack: self.rule.initial_stack }).collect());
		}
	}
	pub fn commit(&mut self, amount: Chip) { self.round.commit(amount); }
	pub fn get_step(&self) -> usize { self.step }
	pub fn get_commitment(&self) -> Chip { self.round.commitment }
	pub fn get_raise(&self) -> Chip { self.round.raise }
	pub fn get_button(&self) -> Option<Token> { self.button }
	pub fn get_acting(&self) -> Option<Token> { if (self.round.active_players.len()) > 0 { Some(self.round.active_players[0].token) } else { None } }
	pub fn get_player(&self, token: Token) -> Option<&RoundPlayer> {
		match self.round.active_players.iter().find(|&player| player.token == token) {
			Some(player) => return Some(player),
			None => {},
		}
		match self.round.committed_players.iter().find(|&player| player.token == token) {
			Some(player) => return Some(player),
			None => {},
		}
		match self.round.folded_players.iter().find(|&player| player.token == token) {
			Some(player) => return Some(player),
			None => {},
		}
		None
	}
	pub fn get_hole_cards(&self, token: Token) -> Vec<Card> {
		match self.get_player(token) {
			Some(player) => player.get_hole_cards(),
			None => Vec::new(),
		}
	}
	pub fn get_community_cards(&self) -> Vec<Card> {
		if (self.round.active_players.len()) > 0 {
			self.round.active_players[0].get_community_cards()
		} else {
			Vec::new()
		}
	}
}

pub enum GameResult {
	
}