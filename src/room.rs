use crate::game::*;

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
	game: Game,
	active: bool,
}

impl Room {
	pub fn new() -> Room {
		Room {
			players: Vec::new(),
			game: Game::new(GameRule::new()),
			active: false,
		}
	}
	fn query(&self, name: &str) -> Option<Token> { match self.players.iter().find(|player| player.name == name) { Some(player) => Some(player.token), None => None, } }
	fn deal(&mut self, shot: GameShot) {
		if let Some(players) = shot.game_players {
			
		}
	}
	pub fn push(&mut self, name: &str, stack: Chip) -> bool { if let None = self.query(name) { self.players.push(RoomPlayer::new(name, stack, self.players.len())); for index in 0..self.players.len() { self.players[index].seat = index }; true } else { false } }
	pub fn pop(&mut self, name: &str) -> bool { if let Some(_) = self.query(name) { self.players.retain(|player| player.name != name); for index in 0..self.players.len() { self.players[index].seat = index }; true } else { false } }
	pub fn start(&mut self) -> bool {
		if self.players.len() >= 2 && self.players.len() < 24 {
			let shot = self.game.load(self.players.iter().map(|player| GamePlayer::new(player.token, player.stack)).collect());
			self.deal(shot);
			true
		}
		else { false }
	}
}
