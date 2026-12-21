use crate::game::*;
use rand::Rng;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Token(u64);

impl Token {
	pub fn new() -> Token { Token(rand::rng().next_u64()) }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct GameRuleUpdate {
	initial_stack: Option<Chip>,
	big_blind: Option<Chip>,
	small_blind: Option<Chip>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum ClientMessage {
	CreateRoom,
	JoinRoom { id: u64, token: String, },
	UpdateGameRule { update: GameRuleUpdate, },
	StartGame,
	Fold { sequence: u64, },
	Bet { sequence: u64, amount: Chip, },
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum ServerErrorMessage {
	InvalidArgument(String),
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum ServerMessage {
	RoomCreated { id: u64, token: String, },
	RoomJoined { token: String, },
	GameRuleUpdated { rule: GameRule, },
	GameStarted,
	GameUpdated,
	GameEnded,
	Error { error: ServerErrorMessage, },
}
