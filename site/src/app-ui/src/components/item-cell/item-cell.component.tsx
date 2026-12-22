import { AttachmentImage } from "~/components/attachment-image/attachment-image.component";
import { Tooltip } from "~/components/tooltip/tooltip.component";
import { HighlightPlayer } from "~/components/highlight-player/highlight-player.component";
import { COPY } from "~/lib/copy/copy.config";
import { formatDateTime } from "~/utils/format";
import { Link } from "@tanstack/react-router";
import type { MouseEvent } from "react";
import { TerminalActivate } from "~/components/terminal-activate/terminal-activate.component";
import { INVENTORY_LOCATION_ID } from "~/lib/items/item.types";
import { ItemLabel } from "~/components/item-label/item-label.component";
import { ItemNoteChip } from "~/components/item-note-chip/item-note-chip.component";
import { ItemHighlights } from "~/components/item-highlights/item-highlights.component";
import { AccountName } from "~/components/account-name/account-name.component";
import { HighlightDisclosure } from "~/components/highlight-disclosure/highlight-disclosure.component";
import { itemHighlights } from "~/lib/items/highlights";
import { charmTooltipDetail } from "~/lib/items/charm-tooltip";
import { stickerTooltipDetail } from "~/lib/items/sticker-tooltip";
import { ITEM_CELL } from "./item-cell.config";
import type { ItemCellProps } from "./item-cell.types";

/**
 * Keeps the player's clicks from selecting the row. The backdrop click is also cancelled, because
 * a surrounding label would otherwise toggle its checkbox.
 */
function isolateClick(event: MouseEvent) {
  event.stopPropagation();
  if (event.target instanceof HTMLDialogElement) event.preventDefault();
}

export function ItemCell({
  item,
  account,
  detail,
  compact = false,
  nameFit,
  currency,
}: ItemCellProps) {
  const { imageSize, stickerSize, charmSize, maxStickers, patternLabel } = ITEM_CELL;
  // A sticker without an image would render as a broken-image glyph; its name is in the item data.
  const stickers = item.stickers
    .filter((sticker) => sticker.imageUrl !== null)
    .slice(0, maxStickers);
  const hasAttachments = stickers.length > 0 || item.charms.length > 0;
  const { tier, reasons } = itemHighlights(item);
  const hasHighlights = tier !== null || reasons.length > 0;
  const videoChip =
    item.videoUrl === null ? null : (
      <span className={ITEM_CELL.playerClass} onClick={isolateClick}>
        <HighlightPlayer videoUrl={item.videoUrl} title={item.name} />
      </span>
    );
  const noteChip = item.note === null ? null : <ItemNoteChip note={item.note} />;
  const attachments = hasAttachments && (
    <span className={ITEM_CELL.attachmentsClass}>
      {stickers.map((sticker, index) => (
        <Tooltip
          key={`${sticker.name}-${index}`}
          name={sticker.name}
          imageUrl={sticker.imageUrl}
          detail={stickerTooltipDetail(sticker, currency)}
        >
          <AttachmentImage src={sticker.imageUrl ?? ""} name={sticker.name} size={stickerSize} />
        </Tooltip>
      ))}
      {item.charms.map((charm, index) => (
        <span
          key={`${charm.name}-${index}`}
          className="ml-1 flex items-center gap-0.5 text-[11px] text-muted-foreground"
        >
          <Tooltip
            name={charm.name}
            imageUrl={charm.imageUrl}
            detail={charmTooltipDetail(charm, currency)}
          >
            {charm.imageUrl !== null && (
              <AttachmentImage src={charm.imageUrl} name={charm.name} size={charmSize} />
            )}
            {charm.pattern !== null && <span>#{charm.pattern}</span>}
          </Tooltip>
          {charm.videoUrl !== null && (
            <span className={ITEM_CELL.playerClass} onClick={isolateClick}>
              <HighlightPlayer videoUrl={charm.videoUrl} title={charm.name} />
            </span>
          )}
        </span>
      ))}
    </span>
  );
  const hasChips = videoChip !== null || noteChip !== null || hasAttachments;
  const chips = hasChips && (
    <div className={ITEM_CELL.chipsClass}>
      {videoChip}
      {noteChip}
      {attachments}
    </div>
  );

  return (
    <ItemLabel
      name={item.name}
      imageUrl={item.imageUrl}
      rarityColor={item.rarityColor}
      customName={item.customName}
      size={imageSize}
      nameFit={nameFit}
      compactOnNarrow={compact}
    >
      {detail && (
        <p className={ITEM_CELL.detailClass} title={detail}>
          {detail}
        </p>
      )}
      {account && <AccountName name={account} className={ITEM_CELL.accountClass} />}
      {item.pattern !== null && !compact && (
        <p className="mt-0.5 text-xs text-muted-foreground">
          {patternLabel} #{item.pattern}
        </p>
      )}
      {item.terminal !== null && (
        <p className="mt-0.5 text-xs text-muted-foreground">
          {item.terminal.isActive ? COPY.terminal.active : COPY.terminal.sealed}
          {item.terminal.expiresAt !== null &&
            ` · ${COPY.terminal.expires} ${formatDateTime(item.terminal.expiresAt)}`}
        </p>
      )}
      {item.terminal !== null &&
        !item.terminal.isActive &&
        item.locationId === INVENTORY_LOCATION_ID && (
          <TerminalActivate itemId={item.id} accountId={item.accountId} name={item.name} />
        )}
      {item.terminal?.isActive === true && item.locationId === INVENTORY_LOCATION_ID && (
        <Link to="/terminals" className="text-[11px] text-muted-foreground hover:text-foreground">
          {COPY.terminal.viewOffer}
        </Link>
      )}
      {/* Reasons and attachments share one line, so the row keeps its fixed height. */}
      {compact ? (
        (hasHighlights || hasChips) && (
          <div className={ITEM_CELL.compactLineClass}>
            <HighlightDisclosure item={item} showCount />
            {chips}
          </div>
        )
      ) : (
        <ItemHighlights item={item}>{chips}</ItemHighlights>
      )}
    </ItemLabel>
  );
}
