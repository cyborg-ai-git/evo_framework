//#========================================================================================================================================
//#   CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git
//#========================================================================================================================================
#![warn(dead_code)]
#![warn(unused_attributes)]
// ---------------------------------------------------------------------------------------------------------------------------------------
//! [cyborgai_app_automation]: v20251191054 ()
//! ## evo_framework
//! ### 202512321
//!
//! The `evo_framework` module defines core traits and types for managing bridge components, 
//! enabling developers to handle various lifecycle events such as connection, disconnection, 
//! error occurrences, and message reception in the Evo framework. These traits and utilities 
//! provide a standardized approach for managing asynchronous operations in distributed systems.
//!
//! The module includes:
//! - Type aliases for event callbacks, such as `EventOnConnected`, `EventOnDisconnected`, 
//!   `EventOnError`, and `EventOnMessage`.
//! - The `IBridgeEvent` trait for managing connection lifecycle event handlers.
//! - The `IBridge` trait for lifecycle and data transmission on connections.
//!
//! [cyborgai_app_automation]:  https://github.com/cyborg-ai-git/evo_automation-rust

#![cfg_attr(
    all(doc, feature = "doc-uml"),
    doc = include_str!("./../../../../Documentation/data/evo_framework.svg")
)]
// ---------------------------------------------------------------------------------------------------------------------------------------

use crate::framework::ID;
use crate::ITime;
use std::sync::Arc;
use wasm_bindgen::JsValue;
// ---------------------------------------------------------------------------------------------------------------------------------------

/// Type alias for the thread-safe callback invoked when a connection is established.
///
/// Represents a function pointer that is called when a connection is successfully established.
/// Requires `Send + Sync` for thread safety.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier (must implement `Send + Sync`)
pub type EventOnConnected<K> = Arc<dyn Fn(K) + Send + Sync + 'static>;

/// Type alias for the thread-safe callback invoked when a connection is disconnected.
///
/// Represents a function pointer that is executed when a connection is gracefully disconnected.
/// Requires `Send + Sync` for thread safety.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier (must implement `Send + Sync`)
pub type EventOnDisconnected<K> = Arc<dyn Fn(K) + Send + Sync + 'static>;

/// Type alias for the thread-safe callback invoked when an error occurs.
///
/// Represents a function pointer that is executed when an error arises while managing a connection.
/// Requires `Send + Sync` for thread safety.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier (must implement `Send + Sync`)
pub type EventOnError<K> = Arc<dyn Fn(K, JsValue) + Send + Sync + 'static>;

/// Type alias for the thread-safe callback invoked when a message is received.
///
/// Represents a function pointer that is called upon receiving a message in the framework.
/// Requires `Send + Sync` for thread safety.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier (must implement `Send + Sync`)
pub type EventOnMessage<K> = Arc<dyn Fn(K, Vec<u8>) + Send + Sync + 'static>;

/// Trait for managing bridge components within the Evo framework.
///
/// This trait provides methods for adding and removing event handlers related to the connection lifecycle,
/// such as `on_connected`, `on_message`, `on_disconnected`, or `on_error`.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier (must implement `Send + Sync`)
/// * `KEvent` - The type representing the key for event handlers (must implement `Send + Sync`)
pub trait IBridgeEvent<K, KEvent>
where
    K: Send + Sync + 'static,
    KEvent: Send + Sync + 'static,
{
    /// Adds a handler for the connection established event.
    ///
    /// This handler is executed when a connection is successfully established.
    ///
    /// # Arguments
    /// * `handler` - The callback function to execute when a connection is established.
    ///
    /// # Returns
    /// * `KEvent` - A key used to reference the added event handler.
    fn add_event_on_connected(
        &mut self,
        handler: EventOnConnected<K>,
    ) -> KEvent;

    /// Removes a handler for the connection established event.
    ///
    /// # Arguments
    /// * `key` - A reference key used to identify the event handler to be removed.
    fn remove_event_on_connected(&mut self, key: KEvent);

    /// Adds a handler for the message received event.
    ///
    /// This handler is executed whenever a message is successfully received.
    ///
    /// # Arguments
    /// * `handler` - A callback specifying the logic to execute on each received message.
    ///
    /// # Returns
    /// * `KEvent` - A reference to the added event handler.
    fn add_event_on_message(
        &mut self,
        handler: EventOnMessage<K>,
    ) -> KEvent;

    /// Removes a handler for the message received event.
    ///
    /// # Arguments
    /// * `key` - A unique identifier corresponding to the registered handler to be removed.
    fn remove_event_on_message(&mut self, key: KEvent);

    /// Adds a handler for the connection disconnected event.
    ///
    /// This handler is executed when an active connection is intentionally or unintentionally disconnected.
    ///
    /// # Arguments
    /// * `handler` - The callback function to invoke upon disconnection.
    ///
    /// # Returns
    /// * `KEvent` - A key associated with the specific event handler.
    fn add_event_on_disconnected(
        &mut self,
        handler: EventOnDisconnected<K>,
    ) -> KEvent;

    /// Removes a handler for the connection disconnected event.
    ///
    /// # Arguments
    /// * `key` - The reference to the event handler being removed.
    fn remove_event_on_disconnected(&mut self, key: KEvent);

    /// Adds a handler for the error event.
    ///
    /// This handler is called any time an error occurs during connection management.
    ///
    /// # Arguments
    /// * `handler` - A callback function that defines the logic for dealing with connection-related errors.
    ///
    /// # Returns
    /// * `KEvent` - A reference key for the registered event handler.
    fn add_event_on_error(
        &mut self,
        handler: EventOnError<K>,
    ) -> KEvent;

    /// Removes a handler for the error event.
    ///
    /// # Arguments
    /// * `key` - The unique identifier of the handler to be removed.
    fn remove_event_on_error(&mut self, key: KEvent);
}

/// Trait for managing the lifecycle and operations of a bridge within the Evo framework.
///
/// This trait combines the capabilities of `ID`, `ITime`, and `IBridgeEvent` to offer a unified interface
/// for initializing, terminating, and interacting with connections.
///
/// # Type Parameters
/// * `K` - The type representing the connection identifier (must implement `Send + Sync`)
/// * `KEvent` - The type representing the event handler key (must implement `Send + Sync`)
pub trait IBridge<K, KEvent>: ID<K> + ITime + IBridgeEvent<K, KEvent>
where
    K: Send + Sync + 'static,
    KEvent: Send + Sync + 'static,
{
    /// Initiates a new connection.
    ///
    /// This function is responsible for establishing a new connection.
    ///
    /// # Returns
    /// * `Result<(), JsValue>` - Returns `Ok` if the connection is successfully established,
    ///   otherwise it returns an `Err` containing the encountered error.
    async fn do_connect(&mut self) -> Result<(), JsValue> {
        Ok(())
    }

    /// Terminates an active connection.
    ///
    /// This function is responsible for disconnecting an active connection.
    ///
    /// # Returns
    /// * `Result<(), JsValue>` - Returns `Ok` if the disconnection is successful,
    ///   otherwise it returns an `Err` containing the encountered error.
    async fn do_disconnect(&mut self) -> Result<(), JsValue> {
        Ok(())
    }

    /// Sends data to a specific connection identifier.
    ///
    /// # Arguments
    /// * `id_peer_to` - A reference to the identifier of the target connection.
    /// * `data` - A reference to a slice of bytes containing the data to be sent.
    ///
    /// # Returns
    /// * `Result<(), JsValue>` - Returns `Ok` if the data is sent successfully,
    ///   otherwise returns an `Err` with the error encountered.
    async fn do_send(
        &mut self,
        _id_peer_to: K,
        _data: &[u8],
    ) -> Result<(), JsValue> {
        Ok(())
    }
}