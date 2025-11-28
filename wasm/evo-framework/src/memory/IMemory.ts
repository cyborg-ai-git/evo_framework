// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import { TypeID } from '../ID';
import { IQuery } from '../IQuery';
import { IEntity } from '../entity/IEntity';

/**
 * Represents core foundational operations for managing entity collections.
 */
export interface IMemory<V extends IEntity> {
    doSet(entity: V): void;
    doSetWithId(id: TypeID, entity: V): void;
    doGet(id: TypeID): V | undefined;
    doQuery<Q extends IQuery<V>>(query: Q): V[];
    doDel(id: TypeID): void;
    doClear(): void;
    toBytes(): Uint8Array;
}
