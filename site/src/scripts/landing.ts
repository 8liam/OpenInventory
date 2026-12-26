import { startItemsView } from "../components/items-view/items-view.client";
import { startMoveDemo } from "../components/move-demo/move-demo.client";
import { startStorageView } from "../components/storage-view/storage-view.client";
import { startTradeUpView } from "../components/trade-up-view/trade-up-view.client";
import { startValueChart } from "../components/value-chart/value-chart.client";
import { startDownload } from "../lib/download/download.client";
import { startTabs } from "../lib/tabs/tabs.client";
import { TABS } from "../lib/tabs/tabs.config";
import { mount } from "../utils/dom/dom";

// The page is complete without this. Each line makes one kind of demo respond.
mount(TABS.root, startTabs);
mount("[data-value-chart]", startValueChart);
mount("[data-items-view]", startItemsView);
mount("[data-storage-view]", startStorageView);
mount("[data-trade-up-view]", startTradeUpView);
mount("[data-move-demo]", startMoveDemo);
mount("[data-download]", startDownload);
