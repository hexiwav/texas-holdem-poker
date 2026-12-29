use crate::game::*;

pub struct RoomPlayer {
	name: String,
	token: Token,
	stack: Chip,
	seat: usize,
}

impl RoomPlayer {
	pub fn new(name: &str, token: Token, stack: Chip, seat: usize) -> RoomPlayer {
		RoomPlayer {
			name: name.to_string(),
			token,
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
	fn query(&self, token: Token) -> Option<&RoomPlayer> { self.players.iter().find(|player| player.token == token) }
	fn deal(&mut self, shot: GameShot) {
		if let Some(players) = shot.game_players {
			
		}
	}
	pub fn join(&mut self, token: Token, stack: Chip) -> bool { if self.query(token).is_none() { self.players.push(RoomPlayer::new(&token.to_string(), token, stack, self.players.len())); for index in 0..self.players.len() { self.players[index].seat = index }; true } else { false } }
	pub fn leave(&mut self, token: Token) { if self.query(token).is_some() { self.players.retain(|player| player.token != token); for index in 0..self.players.len() { self.players[index].seat = index } } }
	pub fn start(&mut self) {
		if self.players.len() >= 2 && self.players.len() < 24 {
			let shot = self.game.load(self.players.iter().map(|player| GamePlayer::new(player.token, player.stack)).collect());
			self.deal(shot);
		}
	}
}
