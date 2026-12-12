use crate::game::*;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ClientMessage {
	Test { cards: [Card; 7], },
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ServerMessage {
	TestResult { result: HandCards, },
	Error { error: String, },
}
