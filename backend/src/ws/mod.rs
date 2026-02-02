//! # WebSocket Module
//!
//! This module handles WebSocket connections for real-time updates.
//!
//! ## How WebSockets Work:
//! 1. Client connects via HTTP, requests upgrade to WebSocket
//! 2. Server accepts, connection becomes bidirectional
//! 3. Both sides can send messages at any time
//! 4. Connection stays open until either side closes
//!
//! ## Our Pattern:
//! - Dashboard connects via WebSocket
//! - Server broadcasts updates when projects change
//! - We use Tokio's broadcast channel for fan-out to all clients
//!
//! ## Key Types:
//! - `broadcast::Sender` - Sends to all subscribers
//! - `broadcast::Receiver` - Receives broadcasted messages
//! - `WebSocket` - Axum's WebSocket connection type

use crate::models::WsMessage;
use axum::{
    extract::{
        ws::{Message, WebSocket},
        State, WebSocketUpgrade,
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use std::sync::Arc;
use tokio::sync::broadcast;

// ============================================
// BROADCASTER
// ============================================

/// Handles broadcasting messages to all connected WebSocket clients.
///
/// ## How broadcast channels work:
/// - One sender can have multiple receivers
/// - When you send, ALL receivers get a copy
/// - If a receiver is too slow, it might miss messages (they're dropped)
///
/// ## Clone is cheap:
/// Cloning the sender just creates another handle to the same channel.
#[derive(Clone)]
pub struct WsBroadcaster {
    /// The sending end of the broadcast channel
    sender: broadcast::Sender<WsMessage>,
}

impl WsBroadcaster {
    /// Create a new broadcaster with the specified buffer size.
    ///
    /// Buffer size = how many messages can be "in flight" before
    /// slow receivers start missing messages.
    pub fn new(buffer_size: usize) -> Self {
        // broadcast::channel returns (Sender, Receiver)
        // We don't need the receiver here - we'll create new ones for each client
        let (sender, _) = broadcast::channel(buffer_size);
        Self { sender }
    }

    /// Broadcast a message to all connected clients.
    ///
    /// If no clients are connected, the message is dropped (that's fine).
    pub fn broadcast(&self, message: WsMessage) {
        // send() returns Err if there are no receivers - we ignore this
        // because it's normal when no dashboards are connected
        let _ = self.sender.send(message);
    }

    /// Create a new receiver for this broadcaster.
    ///
    /// Each WebSocket client gets their own receiver.
    pub fn subscribe(&self) -> broadcast::Receiver<WsMessage> {
        self.sender.subscribe()
    }
}

// ============================================
// WEBSOCKET HANDLER
// ============================================

/// Handle WebSocket upgrade requests.
///
/// ## WebSocket Upgrade Flow:
/// 1. Client sends: GET /ws/live with Upgrade: websocket header
/// 2. This handler receives WebSocketUpgrade extractor
/// 3. We call .on_upgrade() to complete the upgrade
/// 4. Our callback receives the WebSocket connection
///
/// ## Why two functions?
/// - `ws_handler` - Handles the HTTP upgrade request
/// - `handle_socket` - Handles the actual WebSocket connection
pub async fn ws_handler(
    ws: WebSocketUpgrade,                    // Axum extracts upgrade info
    State(broadcaster): State<WsBroadcaster>, // Get our broadcaster
) -> impl IntoResponse {
    // Accept the upgrade and hand off to our socket handler
    ws.on_upgrade(move |socket| handle_socket(socket, broadcaster))
}

/// Handle an active WebSocket connection.
///
/// This runs for the lifetime of a single client connection.
async fn handle_socket(socket: WebSocket, broadcaster: WsBroadcaster) {
    tracing::info!("New WebSocket client connected");

    // Split the socket into sender and receiver halves
    // This allows us to send and receive concurrently
    let (mut ws_sender, mut ws_receiver) = socket.split();

    // Subscribe to broadcasts
    let mut broadcast_rx = broadcaster.subscribe();

    // Spawn a task to forward broadcasts to this client
    //
    // ## tokio::spawn
    // Creates a new async task that runs concurrently.
    // It's like starting a new "thread" but lightweight (called a "green thread").
    let send_task = tokio::spawn(async move {
        // Loop forever, receiving broadcast messages
        loop {
            // Wait for next broadcast message
            match broadcast_rx.recv().await {
                Ok(message) => {
                    // Serialize to JSON
                    let json = match serde_json::to_string(&message) {
                        Ok(j) => j,
                        Err(e) => {
                            tracing::error!("Failed to serialize message: {}", e);
                            continue;
                        }
                    };

                    // Send to WebSocket client
                    if ws_sender.send(Message::Text(json.into())).await.is_err() {
                        // Client disconnected
                        tracing::info!("WebSocket client disconnected (send failed)");
                        break;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    // We missed some messages because we're too slow
                    tracing::warn!("WebSocket client lagged, missed {} messages", n);
                }
                Err(broadcast::error::RecvError::Closed) => {
                    // Channel closed (server shutting down)
                    break;
                }
            }
        }
    });

    // Handle incoming messages from the client
    // (We don't expect many, but we need to keep the connection alive)
    while let Some(result) = ws_receiver.next().await {
        match result {
            Ok(Message::Text(text)) => {
                // Client sent us a text message
                tracing::debug!("Received from client: {}", text);
                // We could handle commands here if needed
            }
            Ok(Message::Close(_)) => {
                // Client requested close
                tracing::info!("WebSocket client requested close");
                break;
            }
            Ok(Message::Ping(data)) => {
                // Ping - Axum handles pong automatically
                tracing::trace!("Received ping: {:?}", data);
            }
            Ok(_) => {
                // Binary or other message types - ignore
            }
            Err(e) => {
                // Connection error
                tracing::error!("WebSocket error: {}", e);
                break;
            }
        }
    }

    // Clean up: abort the send task when client disconnects
    send_task.abort();
    tracing::info!("WebSocket client disconnected");
}

// ============================================
// ROUTER SETUP
// ============================================

use axum::{routing::get, Router};

/// Create the WebSocket router.
///
/// This is separate from the API router and will be merged in main.rs.
pub fn create_ws_router(broadcaster: WsBroadcaster) -> Router {
    Router::new()
        .route("/ws/live", get(ws_handler))
        .with_state(broadcaster)
}
