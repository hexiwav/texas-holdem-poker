use crate::card::*;
use crate::game::*;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ClientMessage {
	Test { cards: Vec<Card>, },
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ServerMessage {
	TestResult { result: HandCards, },
	Error { error: String, },
}
