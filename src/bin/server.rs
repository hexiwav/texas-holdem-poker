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
	pub fn new(name: String) -> Window {
		let (order, mut waiter) = tokio::sync::mpsc::channel::<serde_json::Value>(16);
		let (pick, _) = tokio::sync::broadcast::channel::<serde_json::Value>(16);
		let mut token_names: HashMap<Token, String> = HashMap::new();
		tokio::spawn({
			let pick = pick.clone();
			async move {
				let mut room = Room::new();
				while let Some(value) = waiter.recv().await {
					println!("{value} was sent to room {name}");
					let Some(token_string) = value.get("from").and_then(|value| value.as_str()) else { continue }; // todo: return error
					let Some(token) = Token::from_str(token_string) else { continue };
					let Some(message_type) = value.get("type").and_then(|value| value.as_str()) else { continue }; // todo: return error
					match message_type {
						"join" => {
							let Some(player_name) = value.get("name").and_then(|value| value.as_str()) else { continue }; // todo: return error
							if token_names.iter().find(|(_, name)| *name == player_name).is_some() { continue } // todo: return error
							match room.join(token, Chip::from_value(32)) {
								Ok(()) => {
									println!("{token_string} joined the room {name}");
									token_names.insert(token, player_name.to_string());
									let _ = pick.send(serde_json::json!({"to": token_string, "type": "ack"}));
								},
								Err(error) => {
									println!("{token_string} failed to join the room {name} due to {error}");
									let _ = pick.send(serde_json::json!({"to": token_string, "type": "error", "code": error}));
								}
							}
						},
						"leave" => {
							match room.leave(token) {
								Ok(()) => {
									println!("{token_string} leaved the room {name}");
									token_names.remove(&token);
									let _ = pick.send(serde_json::json!({"to": token_string, "type": "ack"}));
								},
								Err(error) => {
									println!("{token_string} failed to leave the room {name} due to {error}");
									let _ = pick.send(serde_json::json!({"to": token_string, "type": "error", "code": error}));
								}
							}
						},
						"start" => {
							match room.start() {
								Ok(_) => {
									println!("{token_string} started the room");
									let _ = pick.send(serde_json::json!({"to": token_string, "type": "ack"}));
								},
								Err(error) => {
									println!("{token_string} failed to start the room due to {error}");
									let _ = pick.send(serde_json::json!({"to": token_string, "type": "error", "code": error}));
								}
							}
						},
						_ => {}
					}
				}
			}
		});
		Window { order, pick, }
	}
}

#[derive(Clone)]
struct State {
	windows: std::sync::Arc<std::sync::Mutex<HashMap<String, std::sync::Weak<Window>>>>,
}

impl State {
	pub fn new() -> State { State { windows: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())), } }
}

#[tokio::main]
async fn main() {
	let address = "127.0.0.1:8419";
	let router = axum::Router::new().route("/room/{room}", axum::routing::get(room_upgrade)).route("/testclient", axum::routing::get(testclient)).with_state(State::new());
	let listener = tokio::net::TcpListener::bind(address).await.unwrap();
	println!("serving at {address}");
	axum::serve(listener, router).await.unwrap();
}

async fn room_upgrade(axum::extract::State(state): axum::extract::State<State>, axum::extract::Path(name): axum::extract::Path<String>, upgrade: axum::extract::ws::WebSocketUpgrade) -> axum::response::Response {
	let window = {
		let mut windows = state.windows.lock().unwrap();
		match windows.get(&name).and_then(|window| window.upgrade()) {
			Some(window) => window,
			None => {
				let window = std::sync::Arc::new(Window::new(name.clone()));
				windows.insert(name.clone(), std::sync::Arc::downgrade(&window));
				println!("creating room {name}");
				window
			}
		}
	};
	upgrade.on_upgrade(move |connection| room_connection(state, name, window, connection))
}

async fn room_connection(state: State, name: String, window: std::sync::Arc<Window>, connection: axum::extract::ws::WebSocket) {
	let (mut sender, mut receiver) = connection.split();
	let mut waiter = window.pick.subscribe();
	let token = Token::new();
	let token_string = token.to_string();
	let waiter_task = tokio::spawn({
		let token_string = token_string.clone();
		async move {
			loop {
				match waiter.recv().await {
					Ok(mut value) => {
						if let Some(to) = value.get("to") { if to.as_str() != Some(token_string.as_str()) { continue } }
						if let Some(object) = value.as_object_mut() { object.remove("to"); object.remove("from"); }
						let message = serde_json::to_string(&value).unwrap();
						if sender.send(axum::extract::ws::Message::Text(message.into())).await.is_err() { break }
					},
					Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
					Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
				}
			}
		}
	});
	while let Some(Ok(axum::extract::ws::Message::Text(message))) = receiver.next().await {
		if let Ok(mut value) = serde_json::from_str::<serde_json::Value>(&message) { // todo: return error
			if let Some(object) = value.as_object_mut() {
				object.insert(String::from("from"), serde_json::json!(token_string));
				if window.order.send(value).await.is_err() { break }
			}
		}
	}
	let _ = window.order.send(serde_json::json!({"type": "leave", "from": token_string})).await;
	waiter_task.abort();
	drop(window);
	let mut windows = state.windows.lock().unwrap();
	if windows.get(&name).and_then(|window| window.upgrade()).is_none() {
		windows.remove(&name);
	}
}

async fn testclient() -> axum::response::Html<&'static str> {
	axum::response::Html(include_str!("../testclient.html"))
}
