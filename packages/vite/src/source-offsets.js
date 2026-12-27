// The manifest uses UTF-8 bytes. MagicString edits use UTF-16 code units.
// Count a scalar's entire width at its leading byte, even across a block boundary.
const BLOCK = 128;

function width(byte) {
  if (byte < 0x80) return 1;
  if (byte < 0xc0) return 0;
  return byte < 0xf0 ? 1 : 2;
}

export function sourceOffsets(bytes, source, sourceName) {
  // The caller already encoded this source for manifest verification.
  const ascii = bytes.length === source.length;
  let columns;
  if (!ascii) {
    columns = new Uint32Array(Math.floor(bytes.length / BLOCK) + 1);
    let units = 0;
    for (let i = 0; i < bytes.length; i++) {
      units += width(bytes[i]);
      if ((i + 1) % BLOCK === 0) columns[(i + 1) / BLOCK] = units;
    }
  }

  return function toUtf16(offset) {
    if (!Number.isInteger(offset) || offset < 0 || offset > bytes.length ||
        (offset < bytes.length && width(bytes[offset]) === 0)) {
      throw new Error(`Linguini byte span does not end on a UTF-8 boundary in ${sourceName}`);
    }
    if (ascii) return offset;
    const block = Math.floor(offset / BLOCK);
    let units = columns[block];
    for (let i = block * BLOCK; i < offset; i++) units += width(bytes[i]);
    return units;
  };
}
