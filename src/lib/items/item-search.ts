import { itemRowKey } from "./item-key.ts";
import type { ItemView } from "./item.types.ts";

/** Lower-cased searchable text per item, built once so a keystroke doesn't allocate it again. */
const searchText = new WeakMap<ItemView, readonly string[]>();

function searchTextOf(item: ItemView): readonly string[] {
  let text = searchText.get(item);
  if (!text) {
    text = [
      item.id,
      item.name,
      item.customName,
      item.marketHashName,
      item.locationName,
      item.note,
      ...item.stickers.map((sticker) => sticker.name),
      ...item.charms.map((charm) => charm.name),
    ].flatMap((value) => (value ? [value.toLocaleLowerCase()] : []));
    searchText.set(item, text);
  }
  return text;
}

/** Search the item itself, its attachments, its current location, your note and (when given) the account's name or label. */
export function matchesItem(item: ItemView, query: string, accountText?: string): boolean {
  const term = query.trim().toLocaleLowerCase();
  if (!term) return true;
  // Dashboard float links pass a row key, which must land on exactly that item.
  if (itemRowKey(item) === term) return true;
  if (searchTextOf(item).some((value) => value.includes(term))) return true;
  return accountText?.toLocaleLowerCase().includes(term) ?? false;
}
