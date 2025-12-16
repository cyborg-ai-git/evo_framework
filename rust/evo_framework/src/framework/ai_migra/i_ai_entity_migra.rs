//==================================================================================================
//  CyborgAI
//  CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
//  github: https://github.com/cyborg-ai-git
//==================================================================================================
use std::collections::HashSet;
use crate::EnumErrorMessage;
use crate::framework::ai_migra::enum_json_value::EnumValueJSon;
//==================================================================================================
pub type MapIdStr = HashSet<&'static str>;
//==================================================================================================
/// Trait for ai entities that support zero-copy serialization into a buffer
/// for Ai migration from JSON to EATS
pub trait IAiEntityMigra {
    /// ai_id_migra
    /// return API_ID
    fn ai_id_migra() -> &'static str
    where
        Self: Sized;

    /// ai_schema
    /// return ai_entity schemas for MCP/tool compatibility
    fn ai_schema_migra(required: &MapIdStr) -> String
    where
        Self: Sized;

    /// get_ai_id
    /// return ENTITY_ID
    fn get_ai_id_migra(&self) -> &'static str;

    /// to_ai_migra
    /// for Ai migration from JSON to EATS
    fn to_ai_migra(&self) -> String;

    /// ### from_ai_migra
    /// for Ai migration from JSON to EATS
    fn from_ai_migra(ai_entity: &str) -> Result<Self, EnumErrorMessage>
    where
        Self: Sized;

    /// Write JSON directly into buffer (zero-copy for nested entities)
    fn to_ai_migra_into(&self, s: &mut String);

    fn from_json_value(json: &EnumValueJSon) -> Result<Self, EnumErrorMessage>
    where
        Self: Sized;
}
//==================================================================================================
