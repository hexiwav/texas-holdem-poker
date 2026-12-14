use crate::game::*;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct GameRuleUpdate {
	initial_stack: Option<Chip>,
	big_blind: Option<Chip>,
	small_blind: Option<Chip>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ClientMessage {
	CreateRoom,
	JoinRoom { id: u64, token: u64, },
	UpdateGameRule { update: GameRuleUpdate, },
	StartGame,
	Fold { sequence: u64, },
	Bet { sequence: u64, amount: Chip, },
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ServerErrorMessage {
	InvalidArgument(String),
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ServerMessage {
	RoomCreated { id: u64, token: u64, },
	RoomJoined { token: u64, },
	GameRuleUpdated { rule: GameRule, },
	GameStarted,
	GameUpdated,
	GameEnded,
	Error { error: ServerErrorMessage, },
}
