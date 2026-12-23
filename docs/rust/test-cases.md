# What a user can do, and what tests it

Every user-facing case of the app, with what covers it. The list began with the TypeScript app and its 844 tests. Update the row when a test is added.

## How to read it

| Level | Where | What is real |
| --- | --- | --- |
| E2E | `crates/ui/tests/e2e` | Window, mouse and keys, server, loopback HTTP, live connection, database, saved logins. Steam and the web are the fixture's, with a tap that writes down every request |
| E2E-GW | `crates/ui/tests/e2e/wire*.rs` | As E2E, with the real gateway against the GW level's fake Steam and Game Coordinator. One account |
| UI | `crates/ui/tests/headless` | Window and server. The test drives the live connection and may answer for the server |
| HTTP | `crates/server/tests/http` | Server over a socket, replaying every request recorded from the TypeScript server |
| GW | `crates/steam/tests/gateway` | The real gateway against a fake Steam and Game Coordinator that speak the wire format |
| WIRE | `crates/steam/tests/protocol` | The Steam client against recorded frames |
| UNIT | `src/**` of each crate | One function |
| PIC | `ui-pictures` job | A drawn state, for a person to look at. Nothing compares it |

Status: **e2e** has a whole-app test. **partial** is tested below that, or only in part. **missing**
has no test. **person** needs real Steam, a real Mac or eyes; no test here can claim it.

The E2E level stops at the gateway trait: the fixture gateway stands in for Steam, so it does not
move items or time out by itself. The E2E-GW level puts the real gateway under the same window and
server, for the few flows where a mistake costs items. Its time is real, so a request the
Coordinator never answers takes the gateway's fifteen seconds.

## Start and sign-in

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| S1 | First start on an empty folder makes the database and fetches the item files once | E2E `a_first_start_signs_in_with_the_code_…` | e2e |
| S2 | Without an account there is only the sign-in | E2E same; UI `without_an_account_there_is_only_the_sign_in` | e2e |
| S3 | "Show QR code" asks Steam once and shows the code | E2E same | e2e |
| S4 | Scanned code says to approve in the Steam app | E2E same | e2e |
| S5 | Approval adds the account, saves its login, shows the dashboard | E2E same (session file and `accounts` row checked) | e2e |
| S6 | Restart keeps the account signed in, fetches no item file again | E2E `the_account_is_still_signed_in_after_a_restart` | e2e |
| S7 | Steam cannot make a code: message, and a new code works | E2E `a_code_that_steam_cannot_make_…` | e2e |
| S8 | Code ran out: message, nobody added | E2E `a_code_that_ran_out_adds_nobody`; UI `a_code_that_ran_out_can_be_replaced` | e2e |
| S9 | Start pressed twice asks once; a failed start says why | UI `a_start_that_fails_says_why_and_is_not_asked_for_twice` | partial |
| S10 | Focus follows the steps of the sign-in | UI `the_focus_follows_the_steps` | partial |
| S11 | The real QR flow against Steam's protocol (begin, poll, token) | WIRE `qr.rs`, GW `sign_in.rs` | partial |
| S12 | A real phone scans the code and the real account appears | | person |
| S13 | Loading screen before the first state; problem screen when the server cannot be reached | UI `the_frame_waits_for_the_server`, `a_server_that_is_down_…` | partial |

## Accounts

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| A1 | Add another account from Settings; it stays after a restart | E2E `another_account_is_added_from_the_settings_and_stays` | e2e |
| A2 | Signing in to an account that is there adds nothing, says "again" | E2E `signing_in_to_an_account_that_is_there_adds_nothing` | e2e |
| A3 | Closing the dialog calls the code off at Steam | E2E `a_dialog_that_is_closed_calls_the_code_off_at_steam` | e2e |
| A4 | Remove needs its tick; signs out at Steam once; login file and row gone; stays gone | E2E `removing_an_account_signs_it_out_…`; GW `an_account_whose_login_cannot_be_deleted_…`, `a_login_that_cannot_be_deleted_…` for a login that stays | e2e |
| A5 | Switcher changes whose numbers show and remembers it | E2E `the_account_the_prices_the_label_…`; UI `the_switcher_changes_the_account_and_remembers_it` | e2e |
| A6 | Switcher by keyboard, and inside a narrow window | E2E `an_account_chosen_from_the_keyboard_…` (stored, there after a restart). The narrow window is UI `…_narrow_window`: layout, no server part | e2e |
| A7 | All accounts add up | E2E `all_accounts_are_worth_what_each_one_is_worth`; UI `all_accounts_add_up` | e2e |
| A8 | Label set, taken off, stored | E2E `the_account_the_prices_the_label_…` (database checked); UI `a_label_is_stored_and_can_be_taken_off` | e2e |
| A9 | One account fails, the other keeps working; reconnect refused, then works | E2E `an_account_that_fails_leaves_the_other_one_working` | e2e |
| A10 | A page for one account asks which one | E2E `a_coordinator_that_does_not_answer_…`; UI `a_page_for_one_account_asks_which_one` | e2e |
| A11 | Sign in again for a broken account; wrong account is a warning | E2E `a_broken_account_signed_in_again_has_its_page_back`, `signing_in_to_another_account_instead_is_a_warning` | e2e |
| A12 | An idle account connects the first time it is looked at | GW `connecting.rs`; fixture scenario `lazy-account` in HTTP replay | partial |
| A13 | A late answer after cancel does nothing; a finished sign-in is not called off | UI `an_answer_after_the_cancel_does_nothing`, `a_finished_sign_in_is_not_called_off` | partial |
| A14 | Legacy single-account `session.json` moves to `sessions/` | UNIT `session_store` | partial |

## Shell and connection to the server

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| C1 | Navigation reaches every page; current page marked | UI `states.rs`, `layout.rs`; PIC | partial |
| C2 | Keyboard works before a click; Tab order; Escape closes list then dialog | UI `the_keyboard_works_before_anything_was_clicked`, `dialogs.rs`, `controls.rs` | partial |
| C3 | Live connection dropped: data stays, banner, opened again | E2E `a_dropped_live_connection_keeps_the_numbers_and_comes_back_up_to_date` | e2e |
| C4 | A page that failed to load says why and can be tried again | E2E `a_price_list_that_cannot_be_fetched_…` | e2e |
| C5 | Narrow window layout (390) of every ported page | UI `it_fits_a_phone` per page; PIC at 390 | partial |
| C6 | Light and dark, five palettes | UI `the_look_changes_at_once_and_stays`; PIC both themes | partial |
| C7 | Quitting stops the server and closes the database | E2E every `restart` (the next start opens the same file); HTTP `shutdown.rs` | e2e |
| C8 | Window title bar, traffic lights, drag region, real fonts on each system | `ui-macos` screenshot only | person |
| C9 | Screen reader reads names, roles, live regions | | person |
| C10 | External links open in the browser, not in the app (Electron `navigation`) | E2E `the_card_of_an_item_sends_that_item_to_the_game`, `a_reel_goes_to_the_browser_…`: the two links the app has go to the system with the address the server gave; UNIT `platform/links.rs` for what may be opened | e2e |
| C11 | Auto update (Electron `updater`): a check at the start and every six hours, the questions, install at a quit or with "Restart now", and nothing before the app is open | UI `updates.rs`, `desktop/updates.rs`; UNIT `updates/`; `packaging/tests/takeover.*` for the update from Electron, on each release, in `release.yml` | e2e |
| C12 | In a low window the wheel and the keyboard reach the end of every list | UI `page_scroll.rs`; PIC at 390 | partial |
| C13 | Moving over from the Electron app: same database, settings copied once, its files untouched, and back again | `tests/app/handover.mjs` with the released v0.11.0 on all three systems; UNIT `electron/storage.rs`, `platform/stored.rs` | e2e |
| C14 | Old and new app never run together, in either order; a second start ends and brings the first window forward | `tests/app/handover.mjs`; UI `desktop.rs`; UNIT `electron/lock_*.rs`, `platform/instance.rs`. An old app whose socket is gone: UNIT `electron/lock_unix.rs` | e2e |
| C15 | A start that fails, and a server that dies for good, are said in a window, which then quits | UI `desktop.rs`; `tests/app/handover.mjs` for the start | partial |
| C16 | A server that dies is started again and the window carries on (Electron `server-supervisor`) | E2E `a_server_that_dies_is_replaced_and_the_window_shows_what_changed`; UNIT `platform/supervisor.rs` | e2e |
| C17 | Menu entries and their keys | UI `the_menus_keys_work_in_every_window`, `the_menu_bar_has_the_entries_of_the_electron_app` | partial |

## Dashboard

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| D1 | Totals and profit of one account, with its units and item count | E2E first start (value, units, count); UI `the_page_says_what_the_accounts_are_worth`; HTTP replay | e2e |
| D2 | Numbers from an empty database, prices fetched from the web | E2E first start | e2e |
| D3 | Breakdown tabs | UI `the_breakdown_changes_with_its_tab` | partial |
| D4 | Value chart: range, series, value under the pointer | UI `the_chart_follows_…`, `the_chart_tells_…` | partial |
| D5 | Currency and marketplace change the numbers | E2E restart flow (request path and screen); UI `the_settings_of_prices_…` | e2e |
| D6 | CSV and JSON export | E2E `the_exported_history_is_the_one_in_the_database`. Writing the file goes through the system dialog, which needs a person | e2e |
| D7 | The save dialog writes the chosen file | | person |
| D8 | Empty account: zeros, no charms, no minus sign | UI `an_account_with_nothing_in_it_…` | partial |
| D9 | Units still loading are counted and block a refresh | E2E `units_that_still_load_are_counted_and_keep_a_refresh_from_steam` | e2e |
| D10 | Item link opens Items searched for it | UI `an_item_opens_the_items_page_searched_for_it` | partial |
| D11 | Value history survives a restart | E2E restart flow (rows and chart) | e2e |
| D12 | Hourly value snapshot is taken and old ones dropped | E2E `a_value_an_hour_old_is_followed_by_a_new_one`, `a_value_less_than_an_hour_old_is_not_written_again`. Dropping old ones: UNIT `server/src/dashboard/histories.rs` | e2e |

## Cases

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| K1 | Figures per kind (cases, capsules, souvenirs, drops, trade-ups) | UI `it_sums_up_the_cases_first`, `each_kind_has_its_own_figures`; HTTP replay | partial |
| K2 | Sync history: asked once, followed until it ends | E2E `a_sync_is_asked_for_once_followed_and_its_failure_said`; E2E-GW `the_case_history_is_read_with_the_cookies_steam_gives` | e2e |
| K3 | Sync cannot start or fails: says why | E2E same (Steam refuses: said, figures stay, a second try asks again). A request the server turns away: UI `a_sync_that_does_not_start_says_why` | e2e |
| K4 | History parsed from Steam Community pages | UNIT `cases/parser.rs`, `sync_tests.rs` (recorded pages) | partial |
| K5 | Real Steam Community cookies and pages | | person |
| K6 | Case history survives a restart | E2E restart flow (rows) | e2e |
| K7 | Odds explainer, monthly counts, ring under the pointer | UI `cases.rs` | partial |

## Terminals

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| T1 | Lists active with offer, then sealed; asks Steam for each offer once | E2E `an_activation_reaches_steam_once_…` | e2e |
| T2 | Activation needs tick and red button; reaches Steam once with that id | E2E same | e2e |
| T3 | Slow Steam, impatient user: one activation | E2E `a_slow_steam_and_an_impatient_user_activate_once` | e2e |
| T4 | Steam does not confirm: message, still sealed, can try again | E2E `an_activation_steam_does_not_confirm_…` | e2e |
| T5 | Activated elsewhere: server refuses, Steam is not asked | E2E `a_terminal_activated_elsewhere_is_not_activated_again` | e2e |
| T6 | Next offer reaches Steam once each, up to the final one, naming the offer the user saw (`offerId`) | E2E `each_next_offer_reaches_steam_once_…` | e2e |
| T7 | Offer changed elsewhere: shown, not given up | E2E `an_offer_that_changed_elsewhere_…` | e2e |
| T8 | Steam refuses the next offer, or an earlier request is unanswered (409): offer on the table stays | E2E `a_next_offer_steam_refuses_…`; HTTP `terminals.rs`; GW `late_answers.rs` | e2e |
| T9 | Coordinator times out on one offer: that Terminal says so, the other works | E2E `a_coordinator_that_does_not_answer_…` | e2e |
| T10 | Lost answer never repeats the request by itself | E2E `an_activation_whose_answer_is_lost_is_not_sent_again`, `trying_again_after_a_lost_answer_does_not_give_up_another_offer` | e2e |
| T11 | Other prices for an offer; late answer changes nothing | UI `other_prices_…` | partial |
| T12 | What is sent to the Game Coordinator for activate and next offer | E2E-GW `an_activation_reaches_the_coordinator_once`, `the_next_offer_reaches_the_coordinator_once`; GW `terminals.rs` | e2e |
| T13 | A real Terminal is activated on real Steam | | person |
| T14 | Steam connection lost while the Coordinator has an activation: said, not sent again | E2E-GW `an_activation_cut_short_by_a_lost_connection_is_not_sent_again` | e2e |
| T15 | Next offer the Coordinator never answers: said after the wait, and a second press is refused and sends nothing | E2E-GW `a_next_offer_that_times_out_is_not_asked_for_a_second_time` | e2e |

## Settings

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| G1 | Categories take turns | UI `the_categories_take_turns` | partial |
| G2 | Currency and marketplace stored, used after restart | E2E restart flow | e2e |
| G3 | Theme and palette stored | E2E `damaged_choices_start_from_the_defaults_…` (file); UI `the_look_changes_at_once_and_stays` | e2e |
| G4 | Item settings (view, float threshold, sort) stored | E2E `the_settings_of_items_are_on_the_disk_and_chosen_after_a_restart` | e2e |
| G5 | Refresh prices and units reaches Steam once per account | E2E `a_refresh_reaches_steam_once_for_each_account` | e2e |
| G6 | Refresh failure names the account | UI `a_refresh_asks_for_every_account_…` | partial |
| G7 | Reset asks first | UI `a_reset_asks_first` | partial |

## Data on disk

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| F1 | Two restarts change nothing and ask Steam for nothing | E2E `two_restarts_in_a_row_change_nothing_on_the_disk` | e2e |
| F2 | Half-written saved login: the other account works, file untouched | E2E `a_half_written_login_leaves_the_other_account_working` | e2e |
| F3 | Damaged choices file: defaults, stored again | E2E `damaged_choices_start_from_the_defaults_…`; UNIT `platform/stored.rs` for the copy that is kept and a save that fails | e2e |
| F4 | Corrupt database is set aside, accounts still signed in, history not invented | E2E `a_damaged_database_is_set_aside_…`, `a_database_that_is_not_one_at_all_…` | e2e |
| F5 | A database written by the TypeScript app opens unchanged | UNIT `db/tests.rs` (golden database); E2E starts on the fixture's schema | partial |
| F6 | Notes and watchlist rows survive a restart | E2E restart flow (row counts) | partial |
| F7 | A user's real data folder from the TypeScript app | | person |

## Steam trouble

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| X1 | Connection lost: numbers go, message, reconnect brings them back | E2E `a_lost_connection_takes_the_numbers_away_…` | e2e |
| X2 | CS2 running elsewhere is said while it lasts | E2E `cs2_running_elsewhere_is_said_…` | e2e |
| X3 | Price source down: error, try again works | E2E `a_price_list_that_cannot_be_fetched_…` | e2e |
| X4 | Reconnect with backoff, throttled logins, rejected token, session replaced | GW `reconnecting.rs`, `connecting.rs`; WIRE `reconnect.rs`, `logon.rs` | partial |
| X5 | Coordinator hello retries and time-outs | GW `connecting.rs`; WIRE `gc.rs` | partial |
| X6 | Real Steam maintenance, real network loss | | person |
| X7 | A saved login connects: one logon, each unit read once, counts in the database | E2E-GW `the_account_logs_on_once_and_each_unit_is_read_once` | e2e |

## Items

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| I1 | List and cards, view toggle shared with Storage | E2E `the_cards_are_chosen_once_for_both_pages_and_for_the_next_start`; UI `item_list.rs`, `item_grid.rs` (gallery); PIC `lists/` | e2e |
| I2 | Search, kind pills, filters, highlights | E2E `the_files_hold_the_rows_…` (search and place only); UI `item_list.rs` | partial |
| I3 | Sort, stored default sort | UI `item_list.rs`, `table.rs` | partial |
| I4 | Note add, edit, remove; stored | E2E `a_note_is_kept_changed_and_removed_across_restarts` (database row and the request each time); HTTP replay `/api/items/note` | e2e |
| I5 | Inspect card: float, stickers, charms, trade lock, inspect link | E2E `the_card_of_an_item_sends_that_item_to_the_game` (seed, index and link only); UNIT `items/inspect_link.rs` | partial |
| I6 | "Inspect in game" opens CS2 | | person |
| I7 | Export CSV and JSON | E2E `the_files_hold_the_rows_…` (both files against the server's own list, in its order whatever the screen sorts by, as in React); UNIT `core/items/export_csv` | e2e |
| I8 | Pattern tiers and highlight reasons | UNIT `core/items/patterns`, `highlights` | partial |

## Storage

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| U1 | Unit cards: count, value, meter, not loaded | HTTP replay | partial |
| U2 | Move in and out: confirm, exact ids, once | E2E-GW `items_ticked_in_the_list_are_added_…`, `an_item_leaves_a_unit_for_the_inventory_…`; UI `item_transfer.rs` (gallery); GW `moves.rs` | e2e |
| U3 | Stop midway; finished with failures; dismiss | E2E-GW `a_transfer_stopped_midway_…`, `a_connection_lost_during_a_move_…`, `a_move_steam_never_confirms_…`, `a_unit_that_fills_up_…`. After a relogin the units are read again only when the user reloads them, as in the TypeScript server. A lost CS2 session: GW `lost_session.rs`, UNIT `transfer/tests.rs`; GW `moves.rs`, `races.rs`; HTTP replay | e2e |
| U4 | Rename a unit | E2E-GW `a_new_name_for_a_unit_is_sent_once_and_is_there_after_a_restart`; GW `coordinator` rename; HTTP replay | e2e |
| U5 | Organiser rules, plan preview, run plan | E2E-GW `the_plan_the_user_confirmed_is_the_one_steam_is_asked_for`, `an_item_that_left_after_the_dry_run_stops_the_plan_…` (rules are edited at the UI level only); UNIT `core/organiser`; GW `moves.rs` plans | e2e |
| U6 | Two locations or two accounts cannot move together; full unit disabled | UI `item_transfer.rs` | partial |
| U7 | A real move on real Steam | | person |

## Watchlist

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| W1 | Search after a pause, minimum length, results with prices | UI `watchlist_search.rs` (pause, minimum, older answers dropped); E2E `what_is_added_and_removed_…` searches once | partial |
| W2 | Add, shown as added; remove; add again | E2E `what_is_added_and_removed_is_in_the_database_and_there_after_a_restart`; UI `watchlist_search.rs`, `watchlist.rs` | e2e |
| W3 | Change since added; other currency shows a dash | E2E `in_other_prices_the_list_is_asked_for_again_and_nothing_is_written`; UI `watchlist.rs` | e2e |
| W4 | Sorted table, owned count | UI `it_starts_with_the_dearest`, `the_biggest_gain_is_first_…`: order only, no server part beyond the list | partial |

## Trade-up

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| R1 | Pick inputs, slots, no StatTrak mix, pick cheapest, clear | E2E `e2e/tradeup.rs`; UNIT `server/tradeup/tests.rs` | e2e |
| R2 | Outcomes and odds, the Covert contract, a picked skin that leaves the inventory | E2E `e2e/tradeup.rs`, `e2e/wire_tradeup.rs`; UNIT `tradeup/odds.rs`, `outcomes.rs`; HTTP replay | e2e |
| R3 | Finder: filters, results, open in Trade-up | E2E `e2e/tradeup_finder.rs`; UNIT `tradeup/finder.rs`; HTTP replay | e2e |

## The server

| # | Case | Covered by | Status |
| --- | --- | --- | --- |
| P1 | Every recorded request answers as the TypeScript server did, but for the web page and its files, which are gone | HTTP `replay.rs` | partial |
| P2 | Host check, password, write guard, malformed request targets; only this machine can connect | HTTP `security.rs`; the window signs in to its own server: UI `own_server.rs`, UNIT `platform/server.rs` | partial |
| P3 | Shutdown finishes what is under way | HTTP `shutdown.rs` | partial |
| P4 | The program starts on the made-up accounts, runs and ends when asked to | `ui-macos` job, "Run it on the fixture" | partial |
| P5 | Installers for macOS, Windows, Linux install and start | | person |

## Counts

Kept in step with the tables by hand: 121 cases. 70 e2e, 39 partial, 1 missing, 11 person.
