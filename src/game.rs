use crate::card::*;
use rand::Rng;
use itertools::Itertools;
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Chip(u64);

impl Chip {
	pub const ZERO: Chip = Chip(0u64);
	pub fn to_value(&self) -> u64 { self.0 }
	pub fn from_value(value: u64) -> Chip { Chip(value) }
	pub fn divide(&self, divisor: usize, index: usize) -> Chip { Chip((self.0 + index as u64) / divisor as u64) }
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

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Token(u64);

impl Token {
	const VALUE_BASE: &str = "qFkaV,zTowGlsB.xYpeH;dN/cU[rJ'fM]vIQtKAg<ZbOWyLSh>XnPEu?Dj{Cm}Ri";
	pub fn new() -> Token { Token(rand::rng().next_u64()) }
	pub fn to_string(&self) -> String { (0..11).map(|index| Token::VALUE_BASE.chars().nth(((self.0 >> (index * 6)) & 63) as usize).unwrap()).collect() }
	pub fn from_str(string: &str) -> Option<Token> { string.chars().enumerate().try_fold(0, |value, (index, part)| Token::VALUE_BASE.chars().position(|base| base == part).and_then(|position| Some(value | (position << (index * 6)) as u64))).map(Token) }
}

#[derive(Clone, Copy)]
pub struct GameRule {
	pub big_blind: Chip,
	pub small_blind: Chip,
}

impl GameRule {
	pub fn new() -> GameRule {
		GameRule {
			big_blind: Chip::from_value(10),
			small_blind: Chip::from_value(5),
		}
	}
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RoundPlayerStage { Active, Committed, Folded, }
use RoundPlayerStage::*;

#[derive(Clone)]
pub struct RoundPlayer {
	token: Token,
	cards: Vec<Card>,
	stack: Chip,
	commitment: Chip,
	stage: RoundPlayerStage,
	seat: usize,
}

impl RoundPlayer {
	pub fn new(token: Token, stack: Chip, seat: usize) -> RoundPlayer {
		RoundPlayer {
			token,
			cards: Vec::new(),
			stack,
			commitment: Chip::ZERO,
			stage: Active,
			seat,
		}
	}
	pub fn push(&mut self, card: Card) { self.cards.push(card) }
	pub fn best_hand(&self) -> Option<Hand> { self.cards.iter().copied().combinations(5).map(|combination| Hand::new(combination.try_into().ok().unwrap())).max() }
	pub fn commit(&mut self, amount: Chip) -> Option<Chip> {
		let total = self.stack + self.commitment;
		if total > amount { (self.stack, self.commitment) = (total - amount, amount); None }
		else { (self.stack, self.commitment) = (Chip::ZERO, total); self.stage = Committed; Some(total) }
	}
	pub fn fold(&mut self) {
		self.stage = Folded;
	}
	pub fn settle(&mut self, amount: Chip) -> Chip {
		if self.commitment > amount { self.commitment -= amount; amount }
		else { let amount = self.commitment; self.commitment -= amount; amount }
	}
	pub fn get_token(&self) -> Token { self.token }
	pub fn get_cards(&self) -> Vec<Card> { self.cards.clone() }
	pub fn get_stack(&self) -> Chip { self.stack }
	pub fn get_commitment(&self) -> Chip { self.commitment }
	pub fn get_stage(&self) -> RoundPlayerStage { self.stage }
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
	fn deal(&mut self) { let card = self.deck.draw().unwrap(); for player in self.active_players.iter_mut().chain(self.committed_players.iter_mut()) { player.push(card) } }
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
	pub fn get_token(&self) -> Token { self.token }
	pub fn get_stack(&self) -> Chip { self.stack }
}

pub struct Game {
	rule: GameRule,
	round: Round,
	step: usize,
	button: Option<Token>,
}

impl Game {
	pub fn new(rule: GameRule) -> Game { Game { rule, round: Round::new(rule), step: 0, button: None } }
	pub fn load(&mut self, players: Vec<GamePlayer>) -> GameShot { self.button = Some(players[0].token); self.round.load(players); self.shot() }
	pub fn commit(&mut self, amount: Chip) -> GameShot { self.round.commit(amount); self.shot() }
	pub fn fold(&mut self) -> GameShot { self.round.fold(); self.shot() }
	pub fn shot(&mut self) -> GameShot {
		let end = self.round.end();
		GameShot {
			rule: self.rule,
			step: self.step,
			button: self.button,
			acting: if (self.round.active_players.len()) > 0 { Some(self.round.active_players[0].token) } else { None },
			commitment: self.round.commitment,
			raise: self.round.raise,
			round_players: self.round.active_players.iter().chain(self.round.committed_players.iter()).chain(self.round.folded_players.iter()).cloned().collect(),
			game_players: if end { self.step += 1; self.button = None; Some(std::mem::replace(&mut self.round, Round::new(self.rule)).settle()) } else { None },
		}
	}
}

pub struct GameShot {
	pub rule: GameRule,
	pub step: usize,
	pub button: Option<Token>,
	pub acting: Option<Token>,
	pub commitment: Chip,
	pub raise: Chip,
	pub round_players: Vec<RoundPlayer>,
	pub game_players: Option<Vec<GamePlayer>>,
}
