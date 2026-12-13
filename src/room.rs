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
	StartRound,
	Fold { sequence: u64, },
	Bet { sequence: u64, amount: u64, },
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ServerErrorMessage {
	E,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ServerMessage {
	RoomCreated { id: u64, },
	RoomJoined { token: u64, },
	RoomConfigured { game_configuration: GameConfiguration, },
	RoundStarted,
	RoundUpdated,
	RoundEnded,
	Error { error: ServerErrorMessage, },
}
