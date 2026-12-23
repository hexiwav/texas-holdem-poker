use crate::game::*;
use rand::Rng;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Token(u64);

impl Token {
	pub fn new() -> Token { Token(rand::rng().next_u64()) }
}

pub struct RoomPlayer {
	token: Token,
	name: String,
	seat: Option<usize>,
}

impl RoomPlayer {
	pub fn new(name: &str) -> RoomPlayer {
		RoomPlayer {
			token: Token::new(),
			name: name.to_string(),
			seat: None,
		}
	}
}

pub struct Room {
	players: Vec<RoomPlayer>,
	rule: GameRule,
}

impl Room {
	pub fn new() -> Room {
		Room {
			players: Vec::new(),
			rule: GameRule::new(),
		}
	}
	pub fn push(&mut self, name: &str) -> Token { self.players.push(RoomPlayer::new(name)); self.players.last().unwrap().token }
	pub fn query(&self, name: &str) -> Option<Token> { match self.players.iter().find(|player| player.name == name) { Some(player) => Some(player.token), None => None, } }
	pub fn load(&mut self, name: &str) -> Token { match self.query(name) { Some(token) => token, None => self.push(name) } }
}
