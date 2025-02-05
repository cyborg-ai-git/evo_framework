use crate::framework::i_evo::IEvo;
use crate::framework::ID;
use crate::IControl;
use std::sync::{Arc, Mutex};
use std::error::Error;

/// Core trait for objects in the Evo framework.
/// Serves as a blueprint for objects to implement lifecycle methods
/// such as initialization and termination.
pub type OnConnected<K> = Arc<Mutex<Option<Box<dyn Fn(K) + Send + Sync>>>>;
pub type OnDisconnected<K> = Arc<Mutex<Option<Box<dyn Fn(K) + Send + Sync>>>>;
pub type OnError<K> = Arc<Mutex<Option<Box<dyn Fn(K, Box<dyn Error>) + Send + Sync>>>>;
pub type OnMessage<K> = Arc<Mutex<Option<Box<dyn Fn(K, Vec<u8>) + Send + Sync>>>>;

/// Trait for bridging components in the Evo framework.
/// This trait allows setting up callbacks for various events such as connection,
/// disconnection, errors, and message reception.
pub trait IBridge<K>: ID<K> + IControl {
    /// Sets the callback for when the bridge is connected.
    fn set_on_connected(&mut self, callback: OnConnected<K>);

    /// Sets the callback for when the bridge is disconnected.
    fn set_on_disconnected(&mut self, callback: OnDisconnected<K>);

    /// Sets the callback for when an error occurs.
    fn set_on_error(&mut self, callback: OnError<K>);

    /// Sets the callback for when a message is received.
    fn set_on_message(&mut self, callback: OnMessage<K>);
}