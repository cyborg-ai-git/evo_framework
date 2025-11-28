export type TypeTime = bigint;
/**
 * Provides an interface for managing time-related information.
 */
export interface ITime {
    getTime(): TypeTime;
    setTime(time: TypeTime): void;
}
