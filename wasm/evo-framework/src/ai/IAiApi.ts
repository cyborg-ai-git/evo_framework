// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import { IEvo } from '../IEvo';
import { TypeID } from '../ID';
import { IEntity } from '../entity/IEntity';

/**
 * Defines the interface for interacting with AI capabilities.
 */
export interface IAiApi extends IEvo {
    getAiSchemas(): string;
    doInitAi(): void;
    getAiApi(idApi: bigint, aiEntity: string): [TypeID, IEntity];
}
