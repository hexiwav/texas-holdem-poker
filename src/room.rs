use crate::card::*;
use crate::game::*;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum RoomConfiguration {
	InitialStack(u64),
	BigBlind(u64),
	SmallBlind(u64),
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ClientMessage {
	CreateRoom,
	JoinRoom { id: u64, token: u64, },
	ConfigureRoom { configuration: RoomConfiguration, },
	StartGame,
	Fold { sequence: u64, },
	Bet { sequence: u64, amount: u64, },
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ServerErrorMessage {
	InvalidArgument(String),
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ServerMessage {
	RoomCreated { id: u64, },
	RoomJoined { token: u64, },
	RoomConfigured { configuration: GameConfiguration, },
	GameStarted,
	GameUpdated,
	GameEnded,
	Error { error: ServerErrorMessage, },
}
