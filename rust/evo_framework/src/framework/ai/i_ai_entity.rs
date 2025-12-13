//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
//use std::borrow::Cow;
use crate::{EnumError, EnumErrorMessage, IEvo};
use std::fmt::Debug;
//==================================================================================================
pub trait IAiEntity: IEvo + Debug + Send + Sync {
    /// get_ai_id
    /// return ENTITY_ID
    fn get_ai_id() -> &'static str;

    fn get_ai_schema() -> String;
    fn to_ai(&self) -> String;
    fn from_ai(ai_entity: &str) -> Result<Self, EnumErrorMessage>
    where
        Self: Sized;

    //----------------------------------------------------------------------------------------------
    // for Ai migration from JSON to EATS
    //----------------------------------------------------------------------------------------------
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
