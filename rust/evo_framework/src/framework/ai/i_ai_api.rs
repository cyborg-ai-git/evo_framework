//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
use crate::{EnumError, EnumErrorMessage, IEntity, IEvo, TypeID};
use std::fmt::Debug;
//==================================================================================================
pub trait IAiApi: IEvo +Debug + Send + Sync {
    fn get_ai_schemas(&self) -> String;
    fn do_init_ai(&self) -> Result<(), EnumError>;
    fn get_ai_api(&self, ai_api_id: &str, ai_entity: &str) -> Result<(TypeID, Box<dyn IEntity>), EnumErrorMessage>;
}
//==================================================================================================
