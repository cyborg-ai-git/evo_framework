// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import { IEvo } from '../IEvo';

/**
 * An interface for entities that need to be compatible with AI systems.
 */
export interface IAiEntity extends IEvo {
    toAi(level: number): string;
}
