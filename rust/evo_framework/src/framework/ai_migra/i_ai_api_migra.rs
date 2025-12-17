//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
use crate::{EnumError, EnumErrorMessage, IEntity, IEvo, TypeID};
use std::fmt::Debug;
use std::sync::Arc;
//==================================================================================================
///  for Ai migration from JSON to EATS
pub trait IAiApiMigra: IEvo + Debug + Send + Sync {
    /// do_init_migra
    /// to register API events
    fn do_init_migra(&self) -> Result<(), EnumError>;

    /// get_tools_migra
    /// return API_SCHEMA to use with llm
    fn get_tools_migra(&self) -> &'static str;

    /// get_mcp_migra
    /// return ENTITY_SCHEMA to use with llm
    fn get_mcp_migra(&self) -> &'static str;

    /// get_examples_migra
    /// return API examples to use with llm
    fn get_examples_migra(&self) -> &'static str;

    /// get_ai_api
    /// return ENTITY input param
    fn get_ai_api_migra(&self, id_api: &u64, ai_entity: &str) -> Result<(TypeID, Arc<dyn IEntity>), EnumErrorMessage>;
}
//==================================================================================================