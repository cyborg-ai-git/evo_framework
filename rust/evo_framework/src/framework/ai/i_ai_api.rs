//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
use crate::{ID, IEntity, IError, TypeID};
use std::fmt::Debug;
//==================================================================================================
pub trait IAiApi: Debug + Send + Sync {
    fn get_ai_id(&self) -> &'static str;
    fn get_ai_schema(&self) -> String;
    fn do_init_ai(&self) -> Result<(), Box<dyn IError>>;
    fn get_ai_api(&self, ai_api_id: &str, ai_entity: &str) -> Result<(TypeID, Box<dyn IEntity>), Box<dyn IError>>;
}
//==================================================================================================
