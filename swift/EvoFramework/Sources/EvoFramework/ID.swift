// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

public typealias TypeID = Data // 32-byte array representation

/// A protocol representing a generic entity with a unique identifier.
public protocol ID {
    func getId() -> TypeID
    mutating func setId(_ id: TypeID)
}
