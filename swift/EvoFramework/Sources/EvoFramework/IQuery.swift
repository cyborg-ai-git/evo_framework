// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

/// The IQuery protocol defines the structure for creating query objects.
public protocol IQuery {
    associatedtype V: IEntity
    
    func matches(key: TypeID, value: V) -> Bool
}
