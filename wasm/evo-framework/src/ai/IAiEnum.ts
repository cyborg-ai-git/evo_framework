// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import { IEvo } from '../IEvo';

/**
 * Similar to IAiEntity, but specifically for enumerations.
 */
export interface IAiEnum extends IEvo {
    toAi(): string;
}
