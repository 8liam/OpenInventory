/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { makeItem } from "~test/fixtures";
import { render, screen } from "~test/ui";
import { UnitCard } from "./unit-card.component";
import { UNIT_CARD } from "./unit-card.config";

describe("UnitCard footer", () => {
  test("the capacity stays on one line and the thumbnails give up the room", () => {
    const { container } = render(
      <UnitCard
        unit={{ id: "u1", name: "Unit A", itemCount: 1000, loaded: true }}
        items={[makeItem({ imageUrl: "a.png" })]}
        currency="USD"
        selected={false}
        onSelect={() => {}}
        onRename={async () => {}}
      />,
    );
    const capacity = screen.getByText(UNIT_CARD.labels.capacity("1,000", "1,000"), {
      exact: false,
    });
    assert.ok(capacity.classList.contains("whitespace-nowrap"));
    assert.ok(capacity.classList.contains("shrink-0"));
    const thumbs = container.querySelector("img")?.parentElement?.parentElement;
    assert.ok(thumbs);
    assert.ok(thumbs.classList.contains("min-w-0"));
    assert.ok(thumbs.classList.contains("overflow-hidden"));
  });
});
