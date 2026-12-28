use crate::game::*;
use rand::Rng;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Token(u64);

impl Token {
	pub fn new() -> Token { Token(rand::rng().next_u64()) }
}

pub struct RoomPlayer {
	name: String,
	token: Token,
	stack: Chip,
	seat: usize,
}

impl RoomPlayer {
	pub fn new(name: &str, stack: Chip, seat: usize) -> RoomPlayer {
		RoomPlayer {
			name: name.to_string(),
			token: Token::new(),
			stack,
			seat,
		}
	}
}

pub struct Room {
	players: Vec<RoomPlayer>,
	rule: GameRule,
	game: Option<Game>,
}

impl Room {
	pub fn new() -> Room {
		Room {
			players: Vec::new(),
			rule: GameRule::new(),
			game: None,
		}
	}
	fn query(&self, name: &str) -> Option<Token> { match self.players.iter().find(|player| player.name == name) { Some(player) => Some(player.token), None => None, } }
	pub fn push(&mut self, name: &str, stack: Chip) -> bool { if let None = self.query(name) { self.players.push(RoomPlayer::new(name, stack, self.players.len())); true } else { false } }
	pub fn pop(&mut self, name: &str) -> bool { if let Some(_) = self.query(name) { self.players.retain(|player| player.name != name); true } else { false } }
	pub fn start(&mut self) -> bool {
		if let Some(_) = self.game { return false }
		if self.players.len() < 2 { return false }
		self.game = Some(Game::new(self.rule));
		self.game.as_mut().unwrap().load(self.players.iter().map(|player| GamePlayer::new(player.token, player.stack)).collect());
		true
	}
}
