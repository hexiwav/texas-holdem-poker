use texas_holdem_poker::card::*;
use texas_holdem_poker::game::*;
use texas_holdem_poker::room::*;

#[tokio::main]
async fn main() {
	let address = "127.0.0.1:8419";
	let router = axum::Router::new().route("/ws", axum::routing::get(upgrade_handler));
	let listener = tokio::net::TcpListener::bind(address).await.unwrap();
	axum::serve(listener, router).await.unwrap();
}

async fn upgrade_handler(upgrade: axum::extract::ws::WebSocketUpgrade) -> impl axum::response::IntoResponse {
	upgrade.on_upgrade(handle_connection)
}

async fn handle_connection(mut connection: axum::extract::ws::WebSocket) {
	while let Some(Ok(frame)) = connection.recv().await {
		match frame {
			axum::extract::ws::Message::Text(text) => {
				println!("got {}", text);
				let reply = match serde_json::from_str::<ClientMessage>(&text) {
					Ok(client_message) => {
						match client_message {
							_ => {
								ServerMessage::Error { error: ServerErrorMessage::InvalidArgument(String::from("hello")) }
							}
						}
					}
					Err(error) => {
						ServerMessage::Error { error: ServerErrorMessage::InvalidArgument(error.to_string()) }
					}
				};
				if connection.send(axum::extract::ws::Message::Text(serde_json::to_string(&reply).unwrap().into())).await.is_err() {
					break;
				}
			}
			axum::extract::ws::Message::Close(_) => break,
			_ => {}
		}
	}
}
