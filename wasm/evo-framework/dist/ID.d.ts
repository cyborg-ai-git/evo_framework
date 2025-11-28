export type TypeID = Uint8Array;
/**
 * A trait representing a generic entity with a unique identifier.
 */
export interface ID {
    getId(): TypeID;
    setId(id: TypeID): void;
}
