// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import { ID, TypeID } from '../ID';

/**
 * Provides functionality for managing connections and data transfer.
 */
export interface IBridge extends ID {
    getBridgeKind(): number;
    isConnected(): boolean;
    doInit(): Promise<void>;
    doConnect(): Promise<void>;
    doDisconnect(idClient?: TypeID): Promise<void>;
    doSend(idPeerTo: TypeID, data: Uint8Array): Promise<void>;
}
