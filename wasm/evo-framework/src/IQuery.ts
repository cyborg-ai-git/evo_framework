// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import { TypeID } from './ID';
import { IEntity } from './entity/IEntity';

/**
 * The IQuery interface defines the structure for creating query objects.
 */
export interface IQuery<V extends IEntity> {
    matches(key: TypeID, value: V): boolean;
}
