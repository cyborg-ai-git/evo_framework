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
//! {_DOC_}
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
/// * `K` - The type of the connection identifier.
// ---------------------------------------------------------------------------------------------------------------------------------------
use crate::framework::ID;
use std::sync::{Arc, Mutex};
use std::error::Error;
use crate::ITime;
// ---------------------------------------------------------------------------------------------------------------------------------------

pub type OnConnected<K> = Arc<Mutex<Option<Box<dyn Fn(K) + Send + Sync>>>>;

/// Type alias for the callback invoked when a connection is disconnected.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.
pub type OnDisconnected<K> = Arc<Mutex<Option<Box<dyn Fn(K) + Send + Sync>>>>;

/// Type alias for the callback invoked when an error occurs.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.
pub type OnError<K> = Arc<Mutex<Option<Box<dyn Fn(K, Box<dyn Error>) + Send + Sync>>>>;

/// Type alias for the callback invoked when a message is received.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.
pub type OnMessage<K> = Arc<Mutex<Option<Box<dyn Fn(K, Vec<u8>) + Send + Sync>>>>;

/// Trait for bridging components in the Evo framework.
///
/// This trait is responsible for setting handlers for various lifecycle events 
/// (such as connection, disconnection, errors, and message reception) and 
/// defining the connection and disconnection behavior.
///
/// # Type Parameters
/// * `K` - The type of the connection identifier.

// ---------------------------------------------------------------------------------------------------------------------------------------
pub trait IBridge<K>: ID<K> + ITime {
    /// Sets the callback for when the bridge is connected.
    ///
    /// # Arguments
    /// * `callback` - An `OnConnected` callback to be invoked on connection.
    fn set_on_connected(&mut self, callback: OnConnected<K>);

    /// Sets the callback for when the bridge is disconnected.
    ///
    /// # Arguments
    /// * `callback` - An `OnDisconnected` callback to be invoked on disconnection.
    fn set_on_disconnected(&mut self, callback: OnDisconnected<K>);

    /// Sets the callback for when an error occurs.
    ///
    /// # Arguments
    /// * `callback` - An `OnError` callback to handle the error event.
    fn set_on_error(&mut self, callback: OnError<K>);

    /// Sets the callback for when a message is received.
    ///
    /// # Arguments
    /// * `callback` - An `OnMessage` callback to process incoming messages.
    fn set_on_message(&mut self, callback: OnMessage<K>);

    /// Called to initiate a new connection.
    ///
    /// # Returns
    /// * A `Result` indicating success or the error that occurred.
    async fn do_connect(&mut self) -> Result<(), Box<dyn std::error::Error>>;

    /// Called to terminate an active connection.
    ///
    /// # Returns
    /// * A `Result` indicating success or the error that occurred.
    async fn do_disconnect(&mut self) -> Result<(), Box<dyn std::error::Error>>;
}
// ---------------------------------------------------------------------------------------------------------------------------------------