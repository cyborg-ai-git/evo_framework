// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

/// Similar to IAiEntity, but specifically for enumerations.
public protocol IAiEnum: IEvo {
    static func getAiSchema() -> String
    func toAi() -> String
    static func fromAi(_ code: String) throws -> Self
}
