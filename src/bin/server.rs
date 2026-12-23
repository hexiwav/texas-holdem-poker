use texas_holdem_poker::room::*;

#[tokio::main]
async fn main() {
	let address = "127.0.0.1:8419";
	let router = axum::Router::new().route("/room/{room_name}", axum::routing::get(room_upgrade)).route("/testclient", axum::routing::get(testclient));
	let listener = tokio::net::TcpListener::bind(address).await.unwrap();
	axum::serve(listener, router).await.unwrap();
}

async fn room_upgrade(axum::extract::Path(room_name): axum::extract::Path<String>, upgrade: axum::extract::ws::WebSocketUpgrade) -> axum::response::Response {
	upgrade.on_upgrade(move |connection| room_connection(room_name, connection))
}

async fn room_connection(room_name: String, mut connection: axum::extract::ws::WebSocket) {
	while let Some(Ok(frame)) = connection.recv().await {
		match frame {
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
			axum::extract::ws::Message::Binary(_) | axum::extract::ws::Message::Ping(_) | axum::extract::ws::Message::Pong(_) => todo!(),
		}
	}
}

async fn testclient() -> axum::response::Html<&'static str> {
	axum::response::Html(include_str!("../testclient.html"))
}
