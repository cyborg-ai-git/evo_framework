//#========================================================================================================================================
//#   CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git
//#========================================================================================================================================
#![warn(dead_code)]
#![warn(missing_docs)]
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
//! [cyborgai_app_automation]:  https://github.com/cyborg-ai-git/evo_automation-rust

#![cfg_attr(
    all(doc, feature = "doc-uml"),
    doc = include_str!("./../../../../Documentation/data/evo_framework.svg")
)]
// ---------------------------------------------------------------------------------------------------------------------------------------

use crate::framework::ID;
use crate::ITime;
use std::error::Error;
use std::sync::{Arc, Mutex};
use wasm_bindgen::{JsError, JsValue};
// ---------------------------------------------------------------------------------------------------------------------------------------

/// Type alias for the callback invoked when a connection is established.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.
pub type EventOnConnected<K> = Arc<dyn Fn(K) >;

/// Type alias for the callback invoked when a connection is disconnected.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.
pub type EventOnDisconnected<K> = Arc<dyn Fn(K) >;

/// Type alias for the callback invoked when an error occurs.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.
pub type EventOnError<K> = Arc<dyn Fn(K, JsValue)>;

/// Type alias for the callback invoked when a message is received.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.
pub type EventOnMessage<K> = Arc<dyn Fn(K, Vec<u8>) >;

/// Trait for managing bridge components within the Evo framework.
///
/// This trait provides methods for configuring various event handlers associated with connection lifecycle events.
///
/// # Type Parameters
/// * `KEvent` - The type representing the connection identifier.
pub trait IBridgeEvent<KEvent> {
    /// Adds a handler for the connection established event.
    ///
    /// # Arguments
    /// * `handler` - The callback function to execute when a connection is established.
    ///
    /// # Returns
    /// * `KEvent` - A key used to identify the added event handler.
    fn add_event_on_connected(
        &mut self,
        handler: EventOnConnected<KEvent>,
    ) -> KEvent;

    /// Removes a handler for the connection established event.
    ///
    /// # Arguments
    /// * `key` - The key of the event handler to be removed.
    fn remove_event_on_connected(&mut self, key: KEvent);

    /// Adds a handler for the message received event.
    ///
    /// # Arguments
    /// * `handler` - The callback function to execute when a message is received.
    ///
    /// # Returns
    /// * `KEvent` - A key used to identify the added event handler.
    fn add_event_on_message(
        &mut self,
        handler: EventOnMessage<KEvent>,
    ) -> KEvent;

    /// Removes a handler for the message received event.
    ///
    /// # Arguments
    /// * `key` - The key of the event handler to be removed.
    fn remove_event_on_message(&mut self, key: KEvent);

    /// Adds a handler for the connection disconnected event.
    ///
    /// # Arguments
    /// * `handler` - The callback function to execute when a connection is disconnected.
    ///
    /// # Returns
    /// * `KEvent` - A key used to identify the added event handler.
    fn add_event_on_disconnected(
        &mut self,
        handler: EventOnDisconnected<KEvent>,
    ) -> KEvent;

    /// Removes a handler for the connection disconnected event.
    ///
    /// # Arguments
    /// * `key` - The key of the event handler to be removed.
    fn remove_event_on_disconnected(&mut self, key: KEvent);

    /// Adds a handler for the error event.
    ///
    /// # Arguments
    /// * `handler` - The callback function to execute when an error occurs.
    ///
    /// # Returns
    /// * `KEvent` - A key used to identify the added event handler.
    fn add_event_on_error(
        &mut self,
        handler: EventOnError<KEvent>,
    ) -> KEvent;

    /// Removes a handler for the error event.
    ///
    /// # Arguments
    /// * `key` - The key of the event handler to be removed.
    fn remove_event_on_error(&mut self, key: KEvent);
}

/// Trait for managing the lifecycle and operations of a bridge within the Evo framework.
///
/// This trait extends `ID`, `ITime`, and `IBridgeEvent` to provide a comprehensive interface.
/// It enables initiating, disconnecting, and sending data across connections.
///
/// # Type Parameters
/// * `K` - The type representing the connection identifier.
pub trait IBridge<K>: ID<K> + ITime + IBridgeEvent<K> {
    /// Initiates a new connection.
    ///
    /// # Returns
    /// * `Result<(), JsValue>` - `Ok` if the connection is successfully initiated,
    ///   or an `Err` containing the error encountered.
    async fn do_connect(&mut self) -> Result<(), JsValue> {
        Ok(())
    }

    /// Terminates an active connection.
    ///
    /// # Returns
    /// * `Result<(), JsValue>` - `Ok` if the connection is successfully terminated,
    ///   or an `Err` containing the error encountered.
    async fn do_disconnect(&mut self) -> Result<(), JsValue> {
        Ok(())
    }

    /// Sends data to a specified connection identifier.
    ///
    /// # Arguments
    /// * `id_peer_to` - The identifier of the connection to send data to.
    /// * `data` - A reference to a byte slice containing the data to be sent.
    ///
    /// # Returns
    /// * `Result<(), JsValue>` - `Ok` if the data is successfully sent,
    ///   or an `Err` containing the error encountered.
    async fn do_send(
        &mut self,
        id_peer_to: K,
        data: &[u8],
    ) -> Result<(), JsValue> {
        Ok(())
    }
}
