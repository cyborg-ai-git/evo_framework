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
    doc = include_str!("./../../../../Documentation/data/evo_framework.svg")
)]
//!
//==================================================================================================
use std::fmt::Debug;
use async_trait::async_trait;
use crate::framework::i_id::ID;
use crate::{IError, TypeID};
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


#[cfg(not(target_arch = "wasm32"))]
#[async_trait]  // This keeps Send requirement for non-WASM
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
    /// * `Result<(), Box<dyn IError>>` - Success or error during initialization
    async fn do_init(&mut self) -> Result<(), Box<dyn IError>>;

    /// Establishes a connection through the bridge.
    ///
    /// # Returns  
    /// * `Result<(), Box<dyn IError>>` - Success or error during connection
    async fn do_connect(&mut self) -> Result<(), Box<dyn IError>>;

    /// Terminates an existing bridge connection.
    ///
    /// # Returns
    /// * `Result<(), Box<dyn IError>>` - Success or error during disconnection  
    async fn do_disconnect(&mut self) -> Result<(), Box<dyn IError>>;

    /// Transmits data to a specific peer through the bridge.
    ///
    /// # Parameters
    /// * `id_peer_to` - Unique identifier of the destination peer
    /// * `data` - Raw bytes to be transmitted
    ///
    /// # Returns
    /// * `Result<(), Box<dyn IError>>` - Success or error during transmission
    async fn do_send(&self, _id_peer_to: &TypeID, _data: &[u8]) -> Result<(), Box<dyn IError>>;
}
//==================================================================================================
#[cfg(target_arch = "wasm32")]
#[async_trait(?Send)] // This keeps Send requirement for non-WASM
pub trait IBridge: ID + Sync + Debug {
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
    /// * `Result<(), Box<dyn IError>>` - Success or error during initialization
    async fn do_init(&mut self) -> Result<(), Box<dyn IError>>;

    /// Establishes a connection through the bridge.
    ///
    /// # Returns
    /// * `Result<(), Box<dyn IError>>` - Success or error during connection
    async fn do_connect(&self) -> Result<(), Box<dyn IError>>;

    /// Terminates an existing bridge connection.
    ///
    /// # Returns
    /// * `Result<(), Box<dyn IError>>` - Success or error during disconnection
    async fn do_disconnect(&self) -> Result<(), Box<dyn IError>>;

    /// Transmits data to a specific peer through the bridge.
    ///
    /// # Parameters
    /// * `id_peer_to` - Unique identifier of the destination peer
    /// * `data` - Raw bytes to be transmitted
    ///
    /// # Returns
    /// * `Result<(), Box<dyn IError>>` - Success or error during transmission
    async fn do_send(&self, _id_peer_to: &TypeID, _data: &[u8]) -> Result<(), Box<dyn IError>>;
}
//==================================================================================================