// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

/// An interface for entities that need to be compatible with AI systems.
public protocol IAiEntity: IEvo {
    static func getAiSchema() -> String
    func toAi(level: UInt8) -> String
    static func fromAi(_ aiEntity: String, level: UInt8) throws -> Self
}
