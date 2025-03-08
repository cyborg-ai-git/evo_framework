//#========================================================================================================================================
//#   CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git
//#========================================================================================================================================

// ---------------------------------------------------------------------------------------------------------------------------------------
//! [![github]](https://github.com/dtolnay/async-trait)&ensp;[![crates-io]](https://crates.io/crates/async-trait)&ensp;[![docs-rs]](https://docs.rs/async-trait)
//!
//! [github]: https://img.shields.io/badge/github-8da0cb?style=for-the-badge&labelColor=555555&logo=github
//! [crates-io]: https://img.shields.io/badge/crates.io-fc8d62?style=for-the-badge&labelColor=555555&logo=rust
//! [docs-rs]: https://commons.wikimedia.org/wiki/File:Rustacean-orig-noshadow.svg#/media/File:Rustacean-orig-noshadow.svg
//!
//! <br>
//!
//! <h4>Type erasure for async trait methods</h4>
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
#[allow(dead_code)]
#[allow(unused_imports)]
use crate::framework::bridge::i_bridge_event::IBridgeEvent;
use crate::framework::i_id::ID;
use crate::framework::i_time::ITime;
use crate::TypeDefaultID;
use async_trait::async_trait;
// ---------------------------------------------------------------------------------------------------------------------------------------
/// EnumBridgeKind
pub type TypeBridgeKind = u8;
/// Trait for managing bridge components within the Evo framework.
///
/// This trait provides methods for configuring event handlers related to the connection lifecycle
/// (such as connection establishment, disconnection, error handling, and message reception)
/// and for defining connection-related operations.
///
/// # Type Parameters
/// * `K` - The type representing the connection identifier.
///
#[async_trait]
pub trait IBridge: ID + IBridgeEvent + Send + Sync {
    /// Provides the type of the bridge as a 32-bit unsigned integer.
    ///
    /// # Returns
    /// * `TypeBridge` - The type of the bridge.
    fn get_bridge_kind() -> TypeBridgeKind
    where
        Self: Sized;

    /// Initiates a new connection.
    ///
    /// This is an asynchronous method that attempts to establish a connection
    /// utilizing the IBridge functionality.
    ///
    /// # Returns
    /// * `Result<(), Box<dyn std::error::Error>>`:
    ///   - `Ok(())` if the connection was successfully established.
    ///   - `Err(Box<dyn std::error::Error>)` if there is an error during the connection process.
    async fn do_connect(&self) -> Result<(), Box<dyn std::error::Error>>;

    /// Terminates an active connection.
    ///
    /// This is an asynchronous method that gracefully shuts down a previously
    /// established connection.
    ///
    /// # Returns
    /// * `Result<(), Box<dyn std::error::Error>>`:
    ///   - `Ok(())` if the disconnection was successful.
    ///   - `Err(Box<dyn std::error::Error>)` if there is an error during the disconnection process.
    async fn do_disconnect(&self) -> Result<(), Box<dyn std::error::Error>>;

    /// Sends data to a specific connection based on its identifier.
    ///
    /// This asynchronous method attempts to transmit data to a remote connection
    /// identified by `id_peer_to`. If successful, the data is delivered to the
    /// target.
    ///
    /// # Arguments
    /// * `id_peer_to` - A reference to `TypeDefaultID`, representing the identifier
    ///   of the peer connection where the data is sent.
    /// * `data` - A reference to a byte slice containing the data to be transmitted.
    ///
    /// # Returns
    /// * `Result<(), Box<dyn std::error::Error>>`:
    ///   - `Ok(())` if the data was successfully sent.
    ///   - `Err(Box<dyn std::error::Error>)` if there is an error during the data transmission process.
    async fn do_send(
        &self,
        _id_peer_to: &TypeDefaultID,
        _data: &[u8],
    ) -> Result<(), Box<dyn std::error::Error>>;
}
// ---------------------------------------------------------------------------------------------------------------------------------------
