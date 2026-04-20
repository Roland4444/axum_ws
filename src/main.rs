use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::Response,
    routing::get,
    Router,
};
use std::net::SocketAddr;

async fn ws_handler(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(handle_socket)  // ← исправлено: handler_socket → handle_socket
}

async fn handle_socket(mut socket: WebSocket) {
    while let Some(Ok(msg)) = socket.recv().await {
        match msg {
            Message::Text(text) => {
                println!("RECEIVED: {}", text);
                // ← исправлено: is_arr() → is_err()
                if socket.send(Message::Text(format!("ECHO:: {}", text))).await.is_err() {
                    break;  // клиент отключился
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/ws", get(ws_handler));
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("server run @ ws://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
} //https://youtu.be/B9pkdtplToM?list=RDEMgsaij1GTvwLv32X7FgN14Q