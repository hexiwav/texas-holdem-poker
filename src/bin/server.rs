use texas_holdem_poker::room::*;

#[tokio::main]
async fn main() {
	let address = "127.0.0.1:8419";
	let router = axum::Router::new().route("/ws", axum::routing::get(websocket_upgrade_handler)).route("/room/{room}/{action}", axum::routing::post(room_handler)).route("/testclient", axum::routing::get(testclient_handler));
	let listener = tokio::net::TcpListener::bind(address).await.unwrap();
	axum::serve(listener, router).await.unwrap();
}

async fn websocket_upgrade_handler(upgrade: axum::extract::ws::WebSocketUpgrade) -> axum::response::Response {
	upgrade.on_upgrade(websocket_connection_handler)
}

async fn websocket_connection_handler(mut connection: axum::extract::ws::WebSocket) {
	while let Some(Ok(frame)) = connection.recv().await {
		match frame {
			axum::extract::ws::Message::Text(text) => {
				println!("got {}", text);
				let reply = match serde_json::from_str::<ClientMessage>(&text) {
					Ok(client_message) => {
						match client_message {
							_ => {
								ServerMessage::Error { error: ServerErrorMessage::InvalidArgument(String::from("hello")) }
							},
						}
					},
					Err(error) => {
						ServerMessage::Error { error: ServerErrorMessage::InvalidArgument(error.to_string()) }
					},
				};
				if connection.send(axum::extract::ws::Message::Text(serde_json::to_string(&reply).unwrap().into())).await.is_err() {
					break;
				}
			},
			axum::extract::ws::Message::Close(_) => break,
			_ => {},
		}
	}
}

async fn room_handler(axum::extract::Path((room, action)): axum::extract::Path<(String, String)>, body: String) -> axum::response::Response {
	let request = match serde_json::from_str::<serde_json::Value>(&body) {
		Ok(request) => request,
		Err(error) => { return axum::response::IntoResponse::into_response((axum::http::StatusCode::BAD_REQUEST, error.to_string())); },
	};
	println!("handling room={}, action={}", room, action);
	match action.as_str() {
		"join" => {
			axum::response::IntoResponse::into_response(axum::http::StatusCode::OK)
		},
		"quit" => {
			axum::response::IntoResponse::into_response(axum::http::StatusCode::OK)
		},
		"rule" => {
			axum::response::IntoResponse::into_response(axum::http::StatusCode::OK)
		},
		"start" => {
			axum::response::IntoResponse::into_response(axum::http::StatusCode::OK)
		},
		"fold" => {
			axum::response::IntoResponse::into_response(axum::http::StatusCode::OK)
		},
		"commit" => {
			axum::response::IntoResponse::into_response(axum::http::StatusCode::OK)
		},
		_ => axum::response::IntoResponse::into_response((axum::http::StatusCode::NOT_FOUND, "fewafewafewa")),
	}
}

async fn testclient_handler() -> axum::response::Html<&'static str> {
	axum::response::Html(include_str!("../testclient.html"))
}
