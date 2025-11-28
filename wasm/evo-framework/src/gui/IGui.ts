// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import { ID } from '../ID';
import { IEvo } from '../IEvo';

/**
 * A trait for implementing graphical user interface components.
 */
export interface IGui<TInput, TOutput> extends ID, IEvo {
    onView(): Promise<void>;
    onHide(): Promise<void>;
    doView(obj: TInput): TOutput;
    doHide(obj: TInput): Promise<void>;
    doUpdate(obj: TInput): TOutput;
}
