use texas_holdem_poker::game::*;
use texas_holdem_poker::room::*;
use std::collections::HashMap;
use futures_util::StreamExt;
use futures_util::SinkExt;

#[derive(Clone)]
struct Window {
	order: tokio::sync::mpsc::Sender<serde_json::Value>,
	pick: tokio::sync::broadcast::Sender<serde_json::Value>,
}

impl Window {
	pub fn new() -> Window {
		let (order, mut waiter) = tokio::sync::mpsc::channel::<serde_json::Value>(16);
		let (pick, _) = tokio::sync::broadcast::channel::<serde_json::Value>(16);
		tokio::spawn(async move {
			let mut room = Room::new();
			while let Some(value) = waiter.recv().await {
				println!("room got {:?}", value);
				let Some(token_string) = value.get("from").and_then(|value| value.as_str()) else { continue };
				let Some(token) = Token::from_str(token_string) else { continue };
				let Some(message_type) = value.get("type").and_then(|value| value.as_str()) else { continue };
				match message_type {
					"join" => {
						let joined = room.join(token, Chip::from_value(32));
						println!("joined {} {} -> {}", token_string, token.to_string(), joined);
					},
					"leave" => {
						room.leave(token);
						println!("leaved {} {}", token_string, token.to_string());
					},
					_ => {}
				}
			}
		});
		Window { order, pick, }
	}
}

#[derive(Clone)]
struct State {
	windows: std::sync::Arc<std::sync::Mutex<HashMap<String, Window>>>,
}

impl State {
	pub fn new() -> State { State { windows: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())), } }
}

#[tokio::main]
async fn main() {
	let address = "127.0.0.1:8419";
	let router = axum::Router::new().route("/room/{room}", axum::routing::get(room_upgrade)).route("/testclient", axum::routing::get(testclient)).with_state(State::new());
	let listener = tokio::net::TcpListener::bind(address).await.unwrap();
	axum::serve(listener, router).await.unwrap();
}

async fn room_upgrade(axum::extract::State(state): axum::extract::State<State>, axum::extract::Path(room): axum::extract::Path<String>, upgrade: axum::extract::ws::WebSocketUpgrade) -> axum::response::Response {
	let room = state.windows.lock().unwrap().entry(room).or_insert_with(Window::new).clone();
	upgrade.on_upgrade(move |connection| room_connection(room, connection))
}

async fn room_connection(window: Window, mut connection: axum::extract::ws::WebSocket) {
	let (mut sender, mut receiver) = connection.split();
	let mut waiter = window.pick.subscribe();
	let token = Token::new();
	let token_string = token.to_string();
	let waiter_task = tokio::spawn(async move {
		while let Ok(value) = waiter.recv().await {
			let message = serde_json::to_string(&value).unwrap();
			//if let Some(target) = value.get("target") { if target  }
			if sender.send(axum::extract::ws::Message::Text(message.into())).await.is_err() { break }
		}
	});
	while let Some(Ok(axum::extract::ws::Message::Text(message))) = receiver.next().await {
		if let Ok(mut value) = serde_json::from_str::<serde_json::Value>(&message) {
			value["from"] = serde_json::json!(token_string);
			if window.order.send(value).await.is_err() { break }
		}
	}
	window.order.send(serde_json::json!({"type": "disconnect", "from": token_string})).await;
	waiter_task.abort();
}

async fn testclient() -> axum::response::Html<&'static str> {
	axum::response::Html(include_str!("../testclient.html"))
}
