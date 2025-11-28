// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import { EnumError } from './EnumError';
import { IEvo } from './IEvo';

/**
 * EnumErrorMessage provides structured error messages.
 */
export type EnumErrorMessage =
    | { type: 'Simple'; error: EnumError; message: string }
    | { type: 'Stack'; error: EnumError; message: string; stack: string }
    | { type: 'Ai'; error: EnumError; evoVersion: bigint; level: number; line: number; message: string };
