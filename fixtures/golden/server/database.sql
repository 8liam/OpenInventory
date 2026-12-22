-- Written by server/db/db.ts, dumped by scripts/goldens/record-server.ts.
PRAGMA journal_mode = WAL;
CREATE TABLE cache (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    fetched_at INTEGER NOT NULL
  );
CREATE TABLE unit_contents (
    steam_id TEXT NOT NULL,
    unit_id TEXT NOT NULL,
    item_count INTEGER NOT NULL,
    items_json TEXT NOT NULL,
    loaded_at INTEGER NOT NULL,
    PRIMARY KEY (steam_id, unit_id)
  );
CREATE TABLE value_snapshots (
    steam_id TEXT NOT NULL,
    currency TEXT NOT NULL,
    taken_at INTEGER NOT NULL,
    total_value REAL NOT NULL,
    inventory_value REAL NOT NULL,
    storage_value REAL NOT NULL,
    item_count INTEGER NOT NULL,
    PRIMARY KEY (steam_id, currency, taken_at)
  );
CREATE TABLE history_events (
    steam_id TEXT NOT NULL,
    event_id TEXT NOT NULL,
    occurred_at INTEGER NOT NULL,
    event_json TEXT NOT NULL,
    PRIMARY KEY (steam_id, event_id)
  );
CREATE TABLE history_sync (
    steam_id TEXT PRIMARY KEY,
    state_json TEXT NOT NULL
  );
CREATE INDEX history_events_by_time
    ON history_events (steam_id, occurred_at DESC, event_id DESC);
CREATE INDEX value_snapshots_by_time
    ON value_snapshots (taken_at);
CREATE TABLE accounts (
    steam_id TEXT PRIMARY KEY,
    label TEXT,
    added_at INTEGER NOT NULL
  );
CREATE TABLE item_notes (
    steam_id TEXT NOT NULL,
    item_id TEXT NOT NULL,
    note TEXT NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (steam_id, item_id)
  );
CREATE TABLE watchlist (
    market_hash_name TEXT PRIMARY KEY,
    added_at INTEGER NOT NULL,
    added_price REAL NULL,
    added_currency TEXT NULL,
    added_marketplace TEXT NULL
  );
PRAGMA user_version = 3;
BEGIN;
INSERT INTO cache VALUES ('prices:v2:USD:steam', '{"fetchedAt":1794994200000,"entries":[]}', 1794994200000);
INSERT INTO unit_contents VALUES ('76561198000000001', '40000000001', 19, '[{"attribute":[],"equipped_state":[],"id":"5","account_id":null,"inventory":null,"def_index":4001,"quantity":null,"level":null,"quality":null,"flags":null,"origin":null,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":null,"position":0},{"attribute":[],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":0,"def_index":7,"quantity":1,"level":1,"quality":0,"flags":0,"origin":0,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":false,"style":0,"original_id":"0","rarity":0,"position":0},{"attribute":[{"def_index":6,"value":null,"value_bytes":{"type":"Buffer","data":[0,0,141,67]}},{"def_index":7,"value":null,"value_bytes":{"type":"Buffer","data":[154,121,37,68]}},{"def_index":8,"value":null,"value_bytes":{"type":"Buffer","data":[84,87,30,62]}}],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":"30000000001","rarity":5,"position":17,"paint_index":282,"paint_seed":661,"paint_wear":0.15463000535964966},{"attribute":[{"def_index":6,"value":null,"value_bytes":{"type":"Buffer","data":[0,0,48,66]}},{"def_index":7,"value":null,"value_bytes":{"type":"Buffer","data":[0,0,0,0]}},{"def_index":8,"value":null,"value_bytes":{"type":"Buffer","data":[40,116,1,57]}}],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17,"paint_index":44,"paint_seed":0,"paint_wear":0.00012345670256763697},{"attribute":[],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":1073741827,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":0},{"attribute":[],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":2147558213,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":9029},{"attribute":[],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":"Tagged","custom_desc":"Desc","interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17},{"attribute":[{"def_index":111,"value":null,"value_bytes":{"type":"Buffer","data":[10,10,195,137,116,195,169,32,240,159,148,170]}}],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":"Été 🔪","custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17},{"attribute":[{"def_index":111,"value":null,"value_bytes":{"type":"Buffer","data":[10,9,65,116,116,114,105,98,117,116,101]}}],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":"Field","custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17},{"attribute":[{"def_index":80,"value":null,"value_bytes":{"type":"Buffer","data":[57,5,0,0]}},{"def_index":81,"value":null,"value_bytes":{"type":"Buffer","data":[0,0,0,0]}},{"def_index":168,"value":null,"value_bytes":{"type":"Buffer","data":[42,0,0,0]}}],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":9,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17,"kill_eater_value":1337,"kill_eater_score_type":0,"quest_id":42},{"attribute":[{"def_index":75,"value":null,"value_bytes":{"type":"Buffer","data":[128,250,72,105]}}],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17,"tradable_after":"2025-12-22T08:00:00.000Z"},{"attribute":[{"def_index":113,"value":null,"value_bytes":{"type":"Buffer","data":[168,19,0,0]}},{"def_index":114,"value":null,"value_bytes":{"type":"Buffer","data":[0,0,128,62]}},{"def_index":115,"value":null,"value_bytes":{"type":"Buffer","data":[0,0,192,63]}},{"def_index":116,"value":null,"value_bytes":{"type":"Buffer","data":[0,0,72,193]}},{"def_index":278,"value":null,"value_bytes":{"type":"Buffer","data":[36,151,255,60]}},{"def_index":279,"value":null,"value_bytes":{"type":"Buffer","data":[39,160,9,187]}},{"def_index":290,"value":null,"value_bytes":{"type":"Buffer","data":[3,0,0,0]}},{"def_index":117,"value":null,"value_bytes":{"type":"Buffer","data":[76,0,0,0]}},{"def_index":133,"value":null,"value_bytes":{"type":"Buffer","data":[41,35,0,0]}},{"def_index":288,"value":null,"value_bytes":{"type":"Buffer","data":[0,0,0,63]}}],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17,"stickers":[{"slot":3,"sticker_id":5032,"wear":0.25,"scale":1.5,"rotation":-12.5,"offset_x":0.031199999153614044,"offset_y":-0.002099999925121665},{"slot":1,"sticker_id":76,"wear":null,"scale":null,"rotation":null,"offset_x":null,"offset_y":null},{"slot":5,"sticker_id":9001,"wear":null,"scale":null,"rotation":null,"offset_x":0.5,"offset_y":null}]},{"attribute":[{"def_index":299,"value":null,"value_bytes":{"type":"Buffer","data":[17,0,0,0]}},{"def_index":306,"value":null,"value_bytes":{"type":"Buffer","data":[115,16,0,0]}},{"def_index":314,"value":null,"value_bytes":{"type":"Buffer","data":[2,0,0,0]}},{"def_index":321,"value":null,"value_bytes":{"type":"Buffer","data":[77,0,0,0]}},{"def_index":300,"value":9,"value_bytes":{"type":"Buffer","data":[0,0,160,63]}},{"def_index":301,"value":null,"value_bytes":null}],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17},{"attribute":[],"equipped_state":[{"new_class":2,"new_slot":15},{"new_class":3,"new_slot":null}],"id":"30355550001","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17},{"attribute":[],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":{"attribute":[{"def_index":6,"value":null,"value_bytes":{"type":"Buffer","data":[0,0,64,64]}}],"equipped_state":[],"id":"9","account_id":null,"inventory":null,"def_index":1,"quantity":null,"level":null,"quality":null,"flags":null,"origin":null,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":null},"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17},{"attribute":[{"def_index":270,"value":null,"value_bytes":{"type":"Buffer","data":[2,0,0,0]}},{"def_index":271,"value":null,"value_bytes":{"type":"Buffer","data":[0,241,83,101]}}],"equipped_state":[],"id":"30355550178","account_id":39734273,"inventory":17,"def_index":1201,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":"Vault","custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17,"casket_contained_item_count":2},{"attribute":[],"equipped_state":[],"id":"77","account_id":39734273,"inventory":17,"def_index":1201,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17,"casket_contained_item_count":0},{"attribute":[{"def_index":272,"value":null,"value_bytes":{"type":"Buffer","data":[226,239,84,17]}},{"def_index":273,"value":null,"value_bytes":{"type":"Buffer","data":[7,0,0,0]}}],"equipped_state":[],"id":"30355550002","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17,"casket_id":"30355550178"},{"attribute":[{"def_index":272,"value":null,"value_bytes":{"type":"Buffer","data":[5,0,0,0]}}],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":17,"def_index":7,"quantity":1,"level":1,"quality":4,"flags":0,"origin":8,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":5,"position":17}]', 1794994200000);
INSERT INTO unit_contents VALUES ('76561198000000001', '40000000002', 1000, '[{"attribute":[],"equipped_state":[],"id":"5","account_id":null,"inventory":null,"def_index":4001,"quantity":null,"level":null,"quality":null,"flags":null,"origin":null,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":null,"style":null,"original_id":null,"rarity":null,"position":0},{"attribute":[],"equipped_state":[],"id":"30355550001","account_id":39734273,"inventory":0,"def_index":7,"quantity":1,"level":1,"quality":0,"flags":0,"origin":0,"custom_name":null,"custom_desc":null,"interior_item":null,"in_use":false,"style":0,"original_id":"0","rarity":0,"position":0}]', 1794994200000);
INSERT INTO unit_contents VALUES ('76561198000000002', '40000000011', 0, '[]', 1794994200000);
INSERT INTO value_snapshots VALUES ('76561198000000001', 'USD:buff163', 1794994200000, 0.30000000000000004, 0.30000000000000004, 0, 0);
INSERT INTO value_snapshots VALUES ('76561198000000001', 'USD:buff163', 1794990600000, 1e+21, 1e+21, 0, 1);
INSERT INTO value_snapshots VALUES ('76561198000000001', 'USD:buff163', 1794987000000, 12, 12, 0, 2);
INSERT INTO value_snapshots VALUES ('76561198000000001', 'USD:buff163', 1794983400000, 1e-7, 1e-7, 0, 3);
INSERT INTO history_events VALUES ('76561198000000001', 'history1', 1794907800000, '{"id":"history1","occurredAt":1794907800000,"description":"Unlocked a container 🎁","lost":[],"gained":[{"name":"★ Karambit | Doppler","icon":null,"color":"8650AC","type":"CSGO_Type_Knife","wear":"Factory New","statTrak":false,"collection":null}]}');
INSERT INTO history_events VALUES ('76561198000000001', 'history2', 1794821400000, '{"id":"history2","occurredAt":1794821400000,"description":"Unlocked a container 🎁","lost":[],"gained":[{"name":"★ Karambit | Doppler","icon":null,"color":"8650AC","type":"CSGO_Type_Knife","wear":"Factory New","statTrak":false,"collection":null}]}');
INSERT INTO history_sync VALUES ('76561198000000001', '{"complete":false,"resumeFrom":{"time":1790000000,"timeFrac":7,"s":"123"},"updatedAt":1794994200000}');
INSERT INTO history_sync VALUES ('76561198000000002', '{"complete":true,"updatedAt":1794994200000}');
INSERT INTO accounts VALUES ('76561198000000001', NULL, 1794994200000);
INSERT INTO accounts VALUES ('76561198000000002', 'trade', 1794994200000);
INSERT INTO item_notes VALUES ('76561198000000001', '41000000119', 'Blue gem
it''s not for sale; ''really'' 💎', 1794994200000);
INSERT INTO watchlist VALUES ('AK-47 | Redline (Field-Tested)', 1794994200000, 19.5, 'USD', 'buff163');
INSERT INTO watchlist VALUES ('★ Karambit | Doppler (Factory New)', 1794994200000, NULL, NULL, NULL);
COMMIT;
