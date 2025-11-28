// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

/// Defines the interface for interacting with AI capabilities.
public protocol IAiApi: IEvo {
    func getAiSchemas() -> String
    func doInitAi() throws
    func getAiApi(idApi: UInt64, aiEntity: String) throws -> (TypeID, any IEntity)
}
