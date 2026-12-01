/** Sizes and sentinels shared by the base columns and appended rows. */
export const NONE = 0xffffffff;
export const SPAN_SIZE = 8;
export const ROW_SIZE = 32;
export const EXTRA_SIZE = 4;
// A 32-byte row cannot use this capacity bit within the 32-bit wire limit.
export const UTF8_STRINGS = 0x80000000;

/** Internal field storage tags shared by the AST view and walker. */
export const FieldType = Object.freeze({
  Node: 1,
  List: 2,
  String: 3,
  Bool: 4,
  U8: 5,
  I8: 6,
  U16: 7,
  I16: 8,
  U32: 9,
  I32: 10,
  F64: 11,
  Enum: 12,
} as const);
export type FieldType = (typeof FieldType)[keyof typeof FieldType];
