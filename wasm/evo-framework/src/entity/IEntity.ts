// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import { IEvo } from '../IEvo';
import { ID } from '../ID';
import { ITime } from '../ITime';

/**
 * A base interface representing an entity for data modeling and persistence.
 */
export interface IEntity extends IEvo, ID, ITime {
    toBytes(): Uint8Array;
    fromBytesInstance(data: Uint8Array): IEntity;
    toString(): string;
}
