//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
//use std::borrow::Cow;
use std::fmt::Debug;
use crate::{EnumErrorMessage, IEvo};
//==================================================================================================
/// Trait for ai enum that support zero-copy serialization into a buffer
pub trait IAiEnumMigra: IEvo + Debug + Send + Sync {
    /// ai_schema_migra
    /// return ai_entity schemas for MCP/tool compatibility
    fn ai_schema_migra() ->  &'static str;

    /// ### to_ai_migra
    /// for Ai migration from JSON to EATS
    fn to_ai_migra(&self) -> String;

    /// ### from_ai_migra
    /// for Ai migration from JSON to EATS
    fn from_ai_migra(ai_entity: &str) -> Result<Self, EnumErrorMessage>
    where
        Self: Sized;
}
//==================================================================================================
