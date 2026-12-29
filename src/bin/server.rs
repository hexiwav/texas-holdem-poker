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

async fn room_connection(room: Window, mut connection: axum::extract::ws::WebSocket) {
	let (mut sender, mut receiver) = connection.split();
	let mut waiter = room.pick.subscribe();
	let waiter_task = tokio::spawn(async move {
		while let Ok(value) = waiter.recv().await {
			let message = serde_json::to_string(&value).unwrap();
			if sender.send(axum::extract::ws::Message::Text(message.into())).await.is_err() { break }
		}
	});
	while let Some(Ok(axum::extract::ws::Message::Text(message))) = receiver.next().await {
		if let Ok(value) = serde_json::from_str::<serde_json::Value>(&message) {
			if room.order.send(value).await.is_err() { break }
/*
			axum::extract::ws::Message::Text(text) => {
				println!("got {}", text);
				let server_message = match serde_json::from_str::<serde_json::Value>(&text) {
					Ok(client_message) => {
						match client_message {
							_ => {
								serde_json::json!(client_message)
							},
						}
					},
					Err(error) => {
						serde_json::json!(error.to_string())
					},
				};
				if connection.send(axum::extract::ws::Message::Text(serde_json::to_string(&server_message).unwrap().into())).await.is_err() { break; }
			},
			axum::extract::ws::Message::Close(_) => break,
			axum::extract::ws::Message::Binary(_) | axum::extract::ws::Message::Ping(_) | axum::extract::ws::Message::Pong(_) => continue,
*/
		}
	}
	waiter_task.abort();
}

async fn testclient() -> axum::response::Html<&'static str> {
	axum::response::Html(include_str!("../testclient.html"))
}
