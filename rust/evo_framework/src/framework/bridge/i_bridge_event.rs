//#========================================================================================================================================
//#   CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git
//#========================================================================================================================================
#![allow(unused_imports)]
//--------------------------------------------------------------------------------------------------
//! [cyborgai_app_automation]: v20251191054 ()
//! ## IBridge
//!
#![cfg_attr(
    all(doc, feature = "doc-uml"),
    doc = include_str!("./../../../../Documentation/data/evo_framework.svg")
)]
//!
//! [cyborgai_app_automation]:  https://github.com/cyborg-ai-git/evo_automation-rust

///! This module defines the core traits and types for bridging components in the Evo framework.
///! Using these traits, developers can handle events such as connection, disconnection, errors
///! and message reception. It provides a structured mechanism for managing asynchronous operations and
///! lifecycle events in the framework.

/// Type alias for the callback invoked when a connection is established.
///
/// # Type Parameters
/// * `key` - The type of the connection identifier.
//--------------------------------------------------------------------------------------------------

use std::error::Error;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use crate::framework::i_id::ID;
use crate::framework::i_time::ITime;
use async_trait::async_trait;
use crate::{EBridgeError, IError};
//--------------------------------------------------------------------------------------------------

/// Represents a default bridge event, identified by a SHA256.
pub type TypeBridgeEvent = [u8; 32];

/// Represents a unique key for identifying bridge events, defined as a ULONG.
pub type TypeBridgeId = [u8; 32];

/// Represents a unique key for identifying bridge events, defined as a ULONG.
pub type TypeBridgeIdPeer = [u8; 32];

/// Represents a unique key for identifying bridge events, defined as a ULONG.
pub type TypeBridgeEventKey = u64;

/// Type alias for the callback invoked when a connection is established.
pub type EventBridgeOnConnected = Arc<
    dyn Fn(TypeBridgeId, TypeBridgeIdPeer) -> Pin<Box<dyn Future<Output = ()> + Send + 'static>>
    + Send
    + Sync
>;

/// Type alias for the callback invoked when a connection is disconnected.
pub type EventBridgeOnDisconnected = Arc<
    dyn Fn(TypeBridgeId, TypeBridgeIdPeer) -> Pin<Box<dyn Future<Output = ()> + Send + 'static>>
    + Send
    + Sync
>;

/// Type alias for the callback invoked when an error occurs.
pub type EventBridgeOnError = Arc<
    dyn Fn(TypeBridgeId, TypeBridgeIdPeer, Arc<EBridgeError>) -> Pin<Box<dyn Future<Output = ()> + Send + 'static>>
    + Send
    + Sync
>;

/// Type alias for the callback invoked when a message is received.
pub type EventBridgeOnMessage = Arc<
    dyn Fn(TypeBridgeId, TypeBridgeIdPeer, Vec<u8>) -> Pin<Box<dyn Future<Output = ()> + Send + 'static>>
    + Send
    + Sync
>;

#[async_trait]
/// IBridgeEvent event section
pub trait IBridgeEvent {
    /// Adds a handler for the connection established event.
    ///
    /// This handler is executed when a connection is successfully established.
    ///
    /// # Arguments
    /// * `handler` - The callback function to execute when a connection is established.
    ///
    /// # Returns
    /// * `key` - A key used to reference the added event handler.
    async fn add_event_on_connected(&mut self, handler: EventBridgeOnConnected) -> TypeBridgeEventKey;

    /// Removes a handler for the connection established event.
    ///
    /// # Arguments
    /// * `key` - A reference key used to identify the event handler to be removed.
    async fn remove_event_on_connected(&mut self, key: TypeBridgeEventKey);

    /// Adds a handler for the message received event.
    ///
    /// This handler is executed whenever a message is successfully received.
    ///
    /// # Arguments
    /// * `handler` - A callback specifying the logic to execute on each received message.
    ///
    /// # Returns
    /// * `key` - A reference to the added event handler.
    async fn add_event_on_message(&mut self, handler: EventBridgeOnMessage) -> TypeBridgeEventKey;

    /// Removes a handler for the message received event.
    ///
    /// # Arguments
    /// * `key` - A unique identifier corresponding to the registered handler to be removed.
    async fn remove_event_on_message(&mut self, key: TypeBridgeEventKey);

    /// Adds a handler for the connection disconnected event.
    ///
    /// This handler is executed when an active connection is intentionally or unintentionally disconnected.
    ///
    /// # Arguments
    /// * `handler` - The callback function to invoke upon disconnection.
    ///
    /// # Returns
    /// * `key` - A key associated with the specific event handler.
    async fn add_event_on_disconnected(
        &mut self,
        handler: EventBridgeOnDisconnected,
    ) -> TypeBridgeEventKey;

    /// Removes a handler for the connection disconnected event.
    ///
    /// # Arguments
    /// * `key` - The reference to the event handler being removed.
    async fn remove_event_on_disconnected(&mut self, key: TypeBridgeEventKey);

    /// Adds a handler for the error event.
    ///
    /// This handler is called any time an error occurs during connection management.
    ///
    /// # Arguments
    /// * `handler` - A callback function that defines the logic for dealing with connection-related errors.
    ///
    /// # Returns
    /// * `key` - A reference key for the registered event handler.
    async fn add_event_on_error(&mut self, handler: EventBridgeOnError) -> TypeBridgeEventKey;

    /// Removes a handler for the error event.
    ///
    /// # Arguments
    /// * `key` - The unique identifier of the handler to be removed.
    async fn remove_event_on_error(&mut self, key: TypeBridgeEventKey);
}
