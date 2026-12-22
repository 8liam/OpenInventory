export type AttributeSample = {
  readonly def_index: number;
  readonly value?: number;
  readonly value_bytes?: Buffer;
};

/** Fields of CSOEconItem; 64-bit ids are decimal strings. */
export type EconItemSample = {
  readonly id: string;
  readonly def_index: number;
  readonly account_id?: number;
  readonly inventory?: number;
  readonly quantity?: number;
  readonly level?: number;
  readonly quality?: number;
  readonly flags?: number;
  readonly origin?: number;
  readonly custom_name?: string;
  readonly custom_desc?: string;
  readonly attribute?: readonly AttributeSample[];
  readonly interior_item?: EconItemSample;
  readonly in_use?: boolean;
  readonly style?: number;
  readonly original_id?: string;
  readonly equipped_state?: readonly { readonly new_class?: number; readonly new_slot?: number }[];
  readonly rarity?: number;
};

export type ItemSample = { readonly name: string; readonly item: EconItemSample };

/** The parts of a protobufjs generated class the recorder uses. */
export type ProtoType = {
  readonly encode: (message: object) => { readonly finish: () => Uint8Array };
};

export type ProtoSchema = Readonly<Record<string, ProtoType>>;

/** One frame a library put on the wire, named after what caused it. */
export type RecordedFrame = { readonly name: string; readonly hex: string };
