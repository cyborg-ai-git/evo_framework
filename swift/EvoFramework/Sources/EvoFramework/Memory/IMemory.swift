// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

/// Represents core foundational operations for managing entity collections.
public protocol IMemory {
    associatedtype V: IEntity
    
    func doSet(_ entity: V)
    func doSetWithId(id: TypeID, entity: V)
    func doGet(_ id: TypeID) -> V?
    func doQuery<Q: IQuery>(_ query: Q) -> [V] where Q.V == V
    func doDel(_ id: TypeID)
    func doClear()
    func toBytes() throws -> Data
    static func fromBytes(_ data: Data) throws -> Self
}
