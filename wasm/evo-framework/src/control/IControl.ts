// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import { ID } from '../ID';

/**
 * Defines the core lifecycle control interface for objects.
 */
export interface IControl extends ID {
    doInit(): Promise<void>;
    doStart(): Promise<void>;
    doStop(): Promise<void>;
}
