//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
//! [cyborgai_app_automation]: v20251191054 ()
//! ## IEvo
#![cfg_attr(
    all(doc, feature = "doc-uml"),
    doc = include_str!("../../../../documentation/data/evo_framework.svg")
)]
//==================================================================================================
/// Represents an evolutionary versioning trait.
///
/// The `IEvo` trait provides functionality to retrieve version information specific
/// to an implementation. It includes a static method to get the global version
/// of the framework and an instance method to retrieve the version specific to
/// an entity implementing this trait.
pub trait IEvo {
    /// Retrieves the evo type of.
    ///
    /// # Returns
    ///
    /// A `str` representing the evo type .
    fn evo_type() -> &'static str
    where
        Self: Sized,
    {
        ""
    }

    /// Retrieves the global evolutionary version of the framework.
    ///
    /// # Returns
    ///
    /// A `u64` representing the global version of the framework.
    fn evo_version() -> u64
    where
        Self: Sized,
    {
        crate::EVO_VERSION
    }

    /// Retrieves the version of the current instance.
    ///
    /// # Returns
    ///
    /// A `u64` representing the version specific to the current instance.
    fn get_evo_version(&self) -> u64 {
        crate::EVO_VERSION
    }

    /// Retrieves the evo type of the current instance.
    ///
    /// # Returns
    ///
    /// A `str` representing the evo type current instance.
    fn get_evo_type(&self) -> &'static str {
        ""
    }
}
//==================================================================================================
