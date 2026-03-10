//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
//! ## IBridge
//! The bridge interface module provides functionality for managing connections and data transfer
//! between components in the Evo framework.
//!
//! This module defines traits and types that enable:
//! - Bridge type identification
//! - Connection establishment and termination
//! - Asynchronous data transmission between peers
//! - Error handling for bridge operations
#![cfg_attr(
    all(doc, feature = "doc-uml"),
    doc = include_str!("../../../../../documentation/data/evo_framework.svg")
)]
//!
//==================================================================================================
use crate::framework::i_id::ID;
use crate::{EnumError, TypeID};
use async_trait::async_trait;
use std::fmt::Debug;
//==================================================================================================

/// Type alias for the bridge kind identifier. Uses an 8-bit unsigned integer
/// to categorize different types of bridges in the system.
pub type TypeBridgeKind = u8;
//==================================================================================================

/// Defines the core interface for bridge components that enable communication
/// between different parts of the system.
///
/// This trait extends ID, Send, Sync and Debug to provide unique identification
/// and thread-safe asynchronous communication capabilities.

#[async_trait] // This keeps Send requirement for non-WASM
pub trait IBridge: ID + Send + Sync + Debug {
    /// Returns the kind/type identifier for this bridge implementation.
    ///
    /// The bridge kind helps categorize and identify different types of bridges
    /// in the system for appropriate handling.
    ///
    /// # Returns
    /// * `TypeBridgeKind` - An 8-bit identifier representing the bridge type
    fn get_bridge_kind(&self) -> TypeBridgeKind;

    /// Checks if the bridge currently has an active connection.
    ///
    /// Returns the current connection status of the bridge, indicating whether
    /// it is actively connected and able to transmit data.
    ///
    /// # Returns
    /// * `bool` - true if connected, false otherwise
    fn is_connected(&self) -> bool;

    /// Initializes the bridge component with required setup.
    ///
    /// # Returns
    /// * `Result<(), EnumError>` - Success or error during initialization
    async fn do_init(&mut self) -> Result<(), EnumError>;

    /// Establishes a connection through the bridge.
    ///
    /// # Returns  
    /// * `Result<(), EnumError>` - Success or error during connection
    async fn do_connect(&self) -> Result<(), EnumError>;

    /// Terminates an existing bridge connection.
    ///
    /// # Returns
    /// * `Result<(), EnumError>` - Success or error during disconnection
    async fn do_disconnect(&self, id_client: Option<TypeID>) -> Result<(), EnumError>;

    /// Transmits data to a specific peer through the bridge.
    ///
    /// # Parameters
    /// * `id_peer_to` - Unique identifier of the destination peer
    /// * `data` - Raw bytes to be transmitted
    ///
    /// # Returns
    /// * `Result<(), EnumError>` - Success or error during transmission
    async fn do_send(&self, _id_peer_to: &TypeID, _data: &[u8]) -> Result<(), EnumError>;

    /// Synchronous non-blocking send attempt.
    ///
    /// Bridges with sync send capability (e.g. WebSocket server using `unbounded_send()`,
    /// WASM WebSocket using `send_with_array_buffer()`) override this to send without
    /// spawning a task — achieving ~0ns overhead.
    ///
    /// Default returns `Err` (not supported) — caller falls back to `tokio::spawn` + `do_send()`.
    ///
    /// # Parameters
    /// * `id_peer_to` - Unique identifier of the destination peer
    /// * `data` - Raw bytes to be transmitted
    ///
    /// # Returns
    /// * `Ok(())` if sent synchronously
    /// * `Err(EnumError)` if sync send not supported (caller should fallback to async)
    fn try_send_sync(&self, _id_peer_to: &TypeID, _data: &[u8]) -> Result<(), EnumError> {
        Err(EnumError::OperationNotSupported)
    }
}
//==================================================================================================
