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
