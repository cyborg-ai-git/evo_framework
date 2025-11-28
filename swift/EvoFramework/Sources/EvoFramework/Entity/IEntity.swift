// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

/// A base protocol representing an entity for data modeling and persistence.
public protocol IEntity: IEvo, ID, ITime {
    func toBytes() throws -> Data
    static func fromBytes(_ data: Data) throws -> Self
    func fromBytesInstance(_ data: Data) throws -> any IEntity
    func toString() -> String
}
