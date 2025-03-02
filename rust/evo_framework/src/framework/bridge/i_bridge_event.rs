//#========================================================================================================================================
//#   CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git
//#========================================================================================================================================

// ---------------------------------------------------------------------------------------------------------------------------------------
//! [cyborgai_app_automation]: v20251191054 ()
//! ## IBridge
//!
#![cfg_attr(
    all(doc, feature = "doc-uml"),
    doc = include_str!("./../../../../Documentation/data/evo_framework.svg")
)]
//!
//! [cyborgai_app_automation]:  https://github.com/cyborg-ai-git/evo_automation-rust
use crate::framework::i_id::ID;
use crate::framework::i_time::ITime;
///! This module defines the core traits and types for bridging components in the Evo framework.
///! Using these traits, developers can handle events such as connection, disconnection, errors
///! and message reception. It provides a structured mechanism for managing asynchronous operations and
///! lifecycle events in the framework.

/// Type alias for the callback invoked when a connection is established.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.
// ---------------------------------------------------------------------------------------------------------------------------------------
use std::error::Error;
use std::sync::Arc;
// ---------------------------------------------------------------------------------------------------------------------------------------

/// TypeDefaultBridgeEvent
#[allow(dead_code)]
pub type TypeDefaultBridgeEvent = [u8; 32];

/// Type alias for the callback invoked when a connection is disconnected.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.
pub type EventOnConnected<K> = Arc<dyn Fn(K) + Send + Sync>;

/// Type alias for the callback invoked when a connection is disconnected.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.
pub type EventOnDisconnected<K> = Arc<dyn Fn(K) + Send + Sync>;

/// Type alias for the callback invoked when an error occurs.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.
pub type EventOnError<K> = Arc<dyn Fn(K, Box<dyn Error>) + Send + Sync>;

/// Type alias for the callback invoked when a message is received.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.
pub type EventOnMessage<K> = Arc<dyn Fn(K, Vec<u8>) + Send + Sync>;

/// IBridgeEvent event section
pub trait IBridgeEvent<K>: ID + ITime {
    /// Adds a handler for the connection established event.
    ///
    /// This handler is executed when a connection is successfully established.
    ///
    /// # Arguments
    /// * `handler` - The callback function to execute when a connection is established.
    ///
    /// # Returns
    /// * `KEvent` - A key used to reference the added event handler.
    fn add_event_on_connected(&mut self, handler: EventOnConnected<K>) -> u64;

    /// Removes a handler for the connection established event.
    ///
    /// # Arguments
    /// * `key` - A reference key used to identify the event handler to be removed.
    fn remove_event_on_connected(&mut self, key:u64);

    /// Adds a handler for the message received event.
    ///
    /// This handler is executed whenever a message is successfully received.
    ///
    /// # Arguments
    /// * `handler` - A callback specifying the logic to execute on each received message.
    ///
    /// # Returns
    /// * `KEvent` - A reference to the added event handler.
    fn add_event_on_message(&mut self, handler: EventOnMessage<K>) ->u64;

    /// Removes a handler for the message received event.
    ///
    /// # Arguments
    /// * `key` - A unique identifier corresponding to the registered handler to be removed.
    fn remove_event_on_message(&mut self, key: u64);

    /// Adds a handler for the connection disconnected event.
    ///
    /// This handler is executed when an active connection is intentionally or unintentionally disconnected.
    ///
    /// # Arguments
    /// * `handler` - The callback function to invoke upon disconnection.
    ///
    /// # Returns
    /// * `KEvent` - A key associated with the specific event handler.
    fn add_event_on_disconnected(&mut self, handler: EventOnDisconnected<K>) ->u64;

    /// Removes a handler for the connection disconnected event.
    ///
    /// # Arguments
    /// * `key` - The reference to the event handler being removed.
    fn remove_event_on_disconnected(&mut self, key: u64);

    /// Adds a handler for the error event.
    ///
    /// This handler is called any time an error occurs during connection management.
    ///
    /// # Arguments
    /// * `handler` - A callback function that defines the logic for dealing with connection-related errors.
    ///
    /// # Returns
    /// * `KEvent` - A reference key for the registered event handler.
    fn add_event_on_error(&mut self, handler: EventOnError<K>) ->u64;

    /// Removes a handler for the error event.
    ///
    /// # Arguments
    /// * `key` - The unique identifier of the handler to be removed.
    fn remove_event_on_error(&mut self, key: u64);
}
