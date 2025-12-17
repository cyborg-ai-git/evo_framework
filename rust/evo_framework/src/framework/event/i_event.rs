//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
use std::any::Any;
use std::fmt::Debug;
//==================================================================================================
pub trait IEvent: Debug + Any + Send + Sync {
    fn id_event() -> u64
    where
        Self: Sized;

    /// Retrieves the version of the current instance.
    ///
    /// # Returns
    ///
    /// A `u64` representing the version specific to the current instance.
    fn get_id_event(&self) -> u64;
    fn as_any(&self) -> &dyn Any;

    fn as_any_mut(&mut self) -> &mut dyn Any;
}
//==================================================================================================