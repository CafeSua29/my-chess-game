/**
 * Must match `PROTOCOL_VERSION` in crates/host/src/protocol.rs. ts-rs does not export constants,
 * so this one is written by hand; it lives outside ./protocol because that folder is deleted on
 * every type generation. Bump both sides together.
 */
export const PROTOCOL_VERSION = 53;
