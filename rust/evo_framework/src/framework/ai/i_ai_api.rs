//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
use crate::{EnumError, EnumErrorMessage, IEntity, IEvo, TypeID};
use std::fmt::Debug;
//==================================================================================================
pub trait IAiApi: IEvo + Debug + Send + Sync {
    /// ai_id
    /// return API_ID
    fn ai_id() -> &'static str
    where
        Self: Sized;

    /// get_ai_id
    /// return API_ID
    fn get_ai_id(&self) -> &'static str
    where
        Self: Sized;

    /// do_init_ai
    /// to register API events
    fn do_init_ai(&self) -> Result<(), EnumError>;

    /// get_ai_schemas
    /// return API_SCHEMA to use with llm
    fn get_ai_api_schemas(&self) -> String;

    /// get_ai_schemas
    /// return ENTITY_SCHEMA to use with llm
    fn get_ai_entity_schemas(&self) -> String;

    /// get_ai_examples
    /// return API examples to use with llm
    fn get_ai_examples(&self) -> String;

    /// get_ai_api
    /// return ENTITY input param
    fn get_ai_api(&self, id_api: &str, ai_entity: &str) -> Result<(TypeID, Box<dyn IEntity>), EnumErrorMessage>;

    //----------------------------------------------------------------------------------------------
    // for Ai migration from JSON to EATS
    //----------------------------------------------------------------------------------------------
    /// ai_id
    /// return API_ID
    fn ai_id_migra() -> &'static str
    where
        Self: Sized;

    /// get_ai_id_migra
    /// for Ai migration from JSON to EATS
    /// return API_ID
    fn get_ai_id_migra() -> &'static str
    where
        Self: Sized;

    /// do_init_ai_migra
    /// for Ai migration from JSON to EATS
    /// to register API events
    fn do_init_ai_migra(&self) -> Result<(), EnumError>;

    /// get_ai_api
    /// for Ai migration from JSON to EATS
    /// return ENTITY input param
    fn get_ai_api_migra(&self, id_api: &str, ai_entity: &str) -> Result<(TypeID, Box<dyn IEntity>), EnumErrorMessage>;
}
//==================================================================================================
