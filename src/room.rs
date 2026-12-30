use crate::game::*;

pub struct RoomPlayer {
	token: Token,
	stack: Chip,
	seat: usize,
}

impl RoomPlayer {
	pub fn new(token: Token, stack: Chip, seat: usize) -> RoomPlayer {
		RoomPlayer {
			token,
			stack,
			seat,
		}
	}
}

pub struct Room {
	players: Vec<RoomPlayer>,
	game: Game,
	shot: Option<GameShot>,
}

impl Room {
	pub fn new() -> Room {
		Room {
			players: Vec::new(),
			game: Game::new(GameRule::new()),
			shot: None,
		}
	}
	fn query(&mut self, token: Token) -> Option<&mut RoomPlayer> { self.players.iter_mut().find(|player| player.token == token) }
	fn deal(&mut self, shot: GameShot) -> Result<GameShot, String> {
		if let Some(players) = shot.game_players {
			for player in players {
				self.query(player.get_token()).unwrap().stack = player.get_stack();
			}
		}
		Err(String::new()) // todo!!!
	}
	pub fn join(&mut self, token: Token, stack: Chip) -> Result<(), String> {
		if self.shot.is_some() { return Err(String::from("GAME_ALREADY_STARTED")) }
		if self.query(token).is_some() { return Err(String::from("ALREADY_SEATED")) }
		self.players.push(RoomPlayer::new(token, stack, self.players.len()));
		for index in 0..self.players.len() { self.players[index].seat = index }
		Ok(())
	}
	pub fn leave(&mut self, token: Token) -> Result<(), String> {
		if self.shot.is_some() { return Err(String::from("GAME_ALREADY_STARTED")) }
		if self.query(token).is_none() { return Err(String::from("NOT_SEATED")) }
		self.players.retain(|player| player.token != token);
		for index in 0..self.players.len() { self.players[index].seat = index }
		Ok(())
	}
	pub fn start(&mut self) -> Result<GameShot, String> {
		if self.players.len() < 2 { return Err(String::from("TOO_FEW_PLAYERS")) }
		if self.players.len() > 20 { return Err(String::from("TOO_MANY_PLAYERS")) }
		if self.shot.is_some() { return Err(String::from("GAME_ALREADY_STARTED")) }
		let shot = self.game.load(self.players.iter().map(|player| GamePlayer::new(player.token, player.stack)).collect());
		self.deal(shot)
	}
}
