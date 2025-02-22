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
use std::sync::{Arc};
use crate::framework::i_id::ID;
use crate::framework::i_time::ITime;
// ---------------------------------------------------------------------------------------------------------------------------------------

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

/// Trait for managing bridge components within the Evo framework.
///
/// This trait provides methods for configuring event handlers related to the connection lifecycle
/// (such as connection establishment, disconnection, error handling, and message reception)
/// and for defining connection-related operations.
///
/// # Type Parameters
/// * `K` - The type representing the connection identifier.
///
#[allow(async_fn_in_trait)]
pub trait IBridge<K>: ID + ITime {
    /// Sets the callback to be executed when a connection is established.
    ///
    /// # Arguments
    /// * `callback` - The `EventOnConnected` callback to be invoked upon establishing a connection.
    fn set_event_on_connected(&mut self, callback: EventOnConnected<K>);

    /// Sets the callback to be executed when a connection is terminated.
    ///
    /// # Arguments
    /// * `callback` - The `EventOnDisconnected` callback to be invoked upon disconnection.
    fn set_event_on_disconnected(&mut self, callback: EventOnDisconnected<K>);

    /// Sets the callback to handle errors during the bridge operation.
    ///
    /// # Arguments
    /// * `callback` - The `EventOnError` callback to handle error events.
    fn set_event_on_error(&mut self, callback: EventOnError<K>);

    /// Sets the callback to process incoming messages.
    ///
    /// # Arguments
    /// * `callback` - The `EventOnMessage` callback to handle received messages.
    fn set_event_on_message(&mut self, callback: EventOnMessage<K>);

    /// Initiates a new connection.
    ///
    /// # Returns
    /// * `Result<(), Box<dyn std::error::Error>>` - `Ok` if the connection is successfully initiated,
    ///   or an `Err` containing the error encountered.
    async fn do_connect(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    /// Terminates an active connection.
    ///
    /// # Returns
    /// * `Result<(), Box<dyn std::error::Error>>` - `Ok` if the connection is successfully terminated,
    ///   or an `Err` containing the error encountered.
    async fn do_disconnect(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    /// Sends data to a specified connection identifier.
    ///
    /// # Arguments
    /// * `id_peer_to` - The identifier of the connection to send data to.
    /// * `data` - A reference to a byte slice containing the data to be sent.
    ///
    /// # Returns
    /// * `Result<(), Box<dyn std::error::Error>>` - `Ok` if the data is successfully sent,
    ///   or an `Err` containing the error encountered.
    async fn do_send(
        &mut self,
        _id_peer_to: K,
        _data: &[u8],
    ) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}
// ---------------------------------------------------------------------------------------------------------------------------------------
