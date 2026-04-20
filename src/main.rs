use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::Response,
    routing::get,
    Router,
};

async fn ws_handler(ws:WebSocketUpgrade) -> Response {
    ws.on_upgrade(handler_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    while let Some(Ok(msg)) = socket.recv().await{
        match msg {
            Message::Text(text) => {
                println!("RECEIVED: {}", text);
                if socket.send(Message::Text(format!("ECHO:: {}", text))).await.is_arr() {
                    break;
                }

            }
            Message::Close(_) => break,
            _ => {}
 
        }
    }
}

#[tokio::main]
async fn main() {
    let app =  Router::new().route("/ws", get(ws_handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000");
        .await
        .unwrap();
    println!("server run @ ws://127.0.0.1:3000/ws");
    axum::serve(listener, app).await.unwrap();
    
}