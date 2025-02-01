use crate::framework::{i_evo::IEvo, ID};

/// A core trait for graphical objects in the Evo framework.
/// Defines lifecycle methods that allow objects to respond to various events,
/// such as initialization, updates, and termination.
pub trait IGraphic<K>: ID<K> + IEvo {
    /// Invoked when the object becomes visible or active within the graphics system.
    /// This method is typically used to handle initialization tasks or set up
    /// logic specific to the object.
    ///
    /// # Parameters
    /// - `obj`: An optional reference to custom data_doc or context that may
    ///   be needed for initialization.
    fn on_view(&mut self, obj: Option<&dyn std::any::Any>);

    /// Invoked when the object is hidden or removed from the graphics system.
    /// Commonly used for resource cleanup or de-initialization tasks.
    ///
    /// # Parameters
    /// - `obj`: An optional reference to custom data_doc or context that may
    ///   be needed for cleanup.
    fn on_hide(&mut self, obj: Option<&dyn std::any::Any>);

    /// Called during periodic update cycles to enable the object to
    /// perform runtime updates, logic processing, or respond to external changes.
    ///
    /// # Parameters
    /// - `obj`: An optional reference to custom data_doc or context that may
    ///   be useful during the update.
    fn on_update(&mut self, obj: Option<&dyn std::any::Any>);
}