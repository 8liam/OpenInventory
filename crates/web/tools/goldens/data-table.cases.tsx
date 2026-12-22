import { DataTable } from "~/components/data-table/data-table.component";
import { DataTableSkeleton } from "~/components/data-table/data-table.skeleton";
import type {
  DataTableColumn,
  DataTableCompact,
  DataTableProps,
} from "~/components/data-table/data-table.types";
import type { GoldenCases } from "./cases.types";

type Row = { readonly id: number; readonly name: string; readonly price: number | null };

const ROWS: readonly Row[] = [
  { id: 1, name: "Bravo", price: 20 },
  { id: 2, name: "Alpha", price: null },
  { id: 3, name: "Charlie", price: 10 },
];
const MANY_ROWS: readonly Row[] = Array.from({ length: 200 }, (_, index) => ({
  id: index,
  name: `Row ${index}`,
  price: index,
}));
const COLUMNS: readonly DataTableColumn<Row>[] = [
  {
    id: "name",
    header: "Name",
    width: "2fr",
    minWidth: 200,
    sortValue: (row) => row.name,
    cell: (row) => <b>{row.name}</b>,
  },
  {
    id: "price",
    header: "Price",
    width: "80px",
    align: "right",
    sortValue: (row) => row.price,
    cell: (row) => (row.price === null ? "none" : `$${row.price}`),
  },
  { id: "menu", header: "Menu", hideHeader: true, width: "40px", cell: () => null },
  { id: "note", header: "Note", width: "40px", align: "right", cell: () => "n" },
];
// Wider than the recorder's fixed 1280px, so the compact layout takes over.
const WIDE_COLUMNS = COLUMNS.map((column) => ({ ...column, minWidth: 900 }));
const COMPACT: DataTableCompact<Row> = {
  columns: COLUMNS.slice(0, 2),
  rowHeight: 64,
  sortLabel: "Sort by",
  sortOptions: [
    { id: "price-desc", label: "Price, high to low", columnId: "price", direction: "desc" },
    { id: "name-asc", label: "Name", triggerLabel: "A to Z", columnId: "name", direction: "asc" },
  ],
};

function table(overrides: Partial<DataTableProps<Row>> = {}) {
  return <DataTable rows={ROWS} columns={COLUMNS} getRowKey={(row) => row.id} {...overrides} />;
}

export const TABLE_CASES: GoldenCases = {
  plain: { ui: table() },
  "sorted by price": {
    ui: table({ initialSort: { columnId: "price", direction: "desc" }, onRowClick: () => {} }),
  },
  "sorted by a click, twice": {
    ui: table(),
    act: async (user, container) => {
      const header = container.querySelector("button");
      if (header) await user.click(header);
      if (header) await user.click(header);
    },
  },
  selection: {
    ui: table({
      selection: { selected: new Set([2]), onToggle: () => {}, onToggleAll: () => {} },
    }),
  },
  empty: { ui: table({ rows: [] }) },
  windowed: { ui: table({ rows: MANY_ROWS }) },
  compact: {
    ui: table({
      columns: WIDE_COLUMNS,
      compact: COMPACT,
      initialSort: { columnId: "name", direction: "asc" },
    }),
  },
  skeleton: {
    ui: (
      <DataTableSkeleton
        rows={2}
        selectable
        columns={COLUMNS.slice(0, 2).map(({ id, header, width, minWidth, align }) => ({
          id,
          header,
          width,
          minWidth,
          align,
          cell: <i>cell</i>,
        }))}
      />
    ),
  },
};
