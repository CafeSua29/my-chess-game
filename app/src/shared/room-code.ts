// Room codes: six characters a player can read out loud. No 0/O, 1/I: they look alike.
export const ROOM_CODE_ALPHABET = '23456789ABCDEFGHJKLMNPQRSTUVWXYZ';
export const ROOM_CODE_LENGTH = 6;

/** A room code from random bytes (one byte per character; 32 letters, so no bias). */
export function roomCodeFromBytes(bytes: ArrayLike<number>): string {
  if (bytes.length < ROOM_CODE_LENGTH) throw new Error(`a room code needs ${ROOM_CODE_LENGTH} random bytes`);
  let code = '';
  for (let index = 0; index < ROOM_CODE_LENGTH; index += 1) {
    code += ROOM_CODE_ALPHABET[bytes[index] % ROOM_CODE_ALPHABET.length];
  }
  return code;
}

/** The code typed by a player in canonical form, or null when it cannot be one: case, spaces and dashes are ignored. */
export function normalizeRoomCode(text: string): string | null {
  const cleaned = text.toUpperCase().replace(/[\s-]/g, '');
  if (cleaned.length !== ROOM_CODE_LENGTH) return null;
  for (const char of cleaned) {
    if (!ROOM_CODE_ALPHABET.includes(char)) return null;
  }
  return cleaned;
}

/** "ABC-DEF": the code as shown, easier to read out. */
export function formatRoomCode(code: string): string {
  return code.length === ROOM_CODE_LENGTH ? `${code.slice(0, 3)}-${code.slice(3)}` : code;
}
