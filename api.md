## 1. 連線與生命週期規則

- **端點**：`GET /ws/room/{room_id}`（WebSocket 升級）
- **進房即觀戰**：房間不存在時自動建立；連上後預設為**旁觀者**，伺服器立刻推送一次最新 `state`。
- **入座與離座**：旁觀者發送 `join`（房內不重名 `name` + 正整數 `stack`）即可入座；對局中入座者狀態為 `waiting`，下一局開始發牌。發送 `leave` 退回旁觀者（對局中自動棄牌）。
- **斷線處理**：對局中斷開連線視為自動 `fold` 並離座，避免整桌卡死。
- **開局與重開**：盲注由伺服器固定（預設 `small: 10, big: 20`）。當 `game` 為 `null`（初始或一局結束後），**任意非旁觀者玩家**皆可發送 `start` 開始下一局（需 `stack > 0` 玩家 ≥ 2）。
- **籌碼歸零**：單局結算後 `stack == 0` 的玩家自動退回旁觀者，想繼續玩直接重新 `join` 即可。
- **房間聊天**：已入座玩家可發送即時聊天訊息並廣播給全房（含旁觀者）；後端僅即時轉發，不保留歷史紀錄。

## 2. 共用資料格式

### 牌面（`Card`）

```json
{ "suit": "Spade", "rank": 14 }
```

- `suit`：`"Club"` | `"Diamond"` | `"Heart"` | `"Spade"`
- `rank`：`2..14`（`11=J, 12=Q, 13=K, 14=A`）

### RPC 請求對應（`req_id`）

所有 Client → Server 指令皆可帶入可選欄位 `req_id`（字串）。伺服器處理成功時回覆 `{ "type": "ack", "req_id": "..." }`，失敗時回覆 `{ "type": "error", "req_id": "...", "code": "...", "message": "..." }`，方便前端以 `async/await` 封裝呼叫。

## 3. Client → Server（6 條指令）

| `type` | 欄位 | 說明 |
| :--- | :--- | :--- |
| `join` | `name: string`, `stack: number`, `req_id?: string` | 旁觀者入座（`name` 不可與房內玩家重複，`stack > 0`） |
| `leave` | `req_id?: string` | 退回旁觀者（對局中自動棄牌） |
| `start` | `req_id?: string` | 任一在座玩家發起開局／開始下一局（需非對局中且有效玩家 ≥ 2） |
| `fold` | `sequence: number`, `req_id?: string` | 棄牌（須輪到自己且 `sequence` 一致） |
| `commit` | `sequence: number`, `amount: number`, `req_id?: string` | 下注（`amount` 為**整手牌累計投入總額**，詳見下方說明） |
| `chat` | `text: string`, `req_id?: string` | 在座玩家發送聊天訊息（去除前後空白後非空，上限 200 字元） |

### `commit` 與 `sequence` 說明

- **`sequence`**：防重複點擊與過期指令的回合序號。當 `you.sequence > 0` 代表輪到你行動，發送 `fold` 或 `commit` 時原樣帶回即可。
- **`commit.amount`**：代表**從本手牌開局到現在的累計總投入**（跨翻牌／轉牌／河牌不歸零）：
  - **過牌 / 跟注**：`amount = min(game.table_commitment, my.commitment + my.stack)`
  - **加注**：`amount >= game.table_commitment + game.min_raise`（且不超過 `my.commitment + my.stack`）
  - **全下（All-in）**：`amount = my.commitment + my.stack`

## 4. Server → Client（5 種事件）

### 4.1 `state`（核心完整快照，每次房間或牌局變動推播給全員）

公牌放在公開的 `game.community_cards`（旁觀者可見），個人底牌與行動序號放在 `you` 裡依連線過濾：

```json
{
  "type": "state",
  "room_id": "1",
  "blinds": { "small": 10, "big": 20 },
  "spectator_count": 2,
  "you": {
    "seat": 1,
    "name": "Alice",
    "hole_cards": [
      { "suit": "Heart", "rank": 14 },
      { "suit": "Spade", "rank": 13 }
    ],
    "sequence": 12
  },
  "players": [
    { "seat": 0, "name": "Bob", "stack": 0, "commitment": 100, "status": "all_in" },
    { "seat": 1, "name": "Alice", "stack": 700, "commitment": 300, "status": "active" },
    { "seat": 2, "name": "Carol", "stack": 700, "commitment": 300, "status": "active" }
  ],
  "game": {
    "hand_id": 3,
    "pots": [
      { "amount": 300, "eligible_seats": [0, 1, 2] },
      { "amount": 400, "eligible_seats": [1, 2] }
    ],
    "table_commitment": 300,
    "min_raise": 200,
    "dealer_seat": 0,
    "acting_seat": 1,
    "community_cards": [
      { "suit": "Club", "rank": 10 },
      { "suit": "Diamond", "rank": 7 },
      { "suit": "Heart", "rank": 2 }
    ]
  }
}
```

- **旁觀者視角**：`you` 為 `{ "seat": null, "name": null, "hole_cards": null, "sequence": 0 }`。
- **未開局 / 等待下一局**：`game` 為 `null`。
- **`players[].status`**：`"waiting"`（局中入座等下局）| `"active"` | `"folded"` | `"all_in"`。
- **主池與邊池（`game.pots`）**：`pots[0]` 為主池，`pots[1..]` 為邊池，`eligible_seats` 為有資格爭奪該池的未棄牌座位。

### 4.2 `hand_result`（單手牌結算時推播一次）

```json
{
  "type": "hand_result",
  "hand_id": 3,
  "community_cards": [
    { "suit": "Club", "rank": 10 },
    { "suit": "Diamond", "rank": 7 },
    { "suit": "Heart", "rank": 2 },
    { "suit": "Spade", "rank": 9 },
    { "suit": "Club", "rank": 4 }
  ],
  "revealed_hands": [
    { "seat": 0, "cards": [{ "suit": "Club", "rank": 12 }, { "suit": "Heart", "rank": 12 }] },
    { "seat": 1, "cards": [{ "suit": "Heart", "rank": 14 }, { "suit": "Spade", "rank": 13 }] }
  ],
  "pot_awards": [
    { "pot_index": 0, "amount": 300, "winner_seats": [0] },
    { "pot_index": 1, "amount": 400, "winner_seats": [1, 2] }
  ],
  "deltas": [
    { "seat": 0, "name": "Bob", "delta": 200, "stack": 300 },
    { "seat": 1, "name": "Alice", "delta": -100, "stack": 900 },
    { "seat": 2, "name": "Carol", "delta": -100, "stack": 900 }
  ]
}
```

> 推送 `hand_result` 後，伺服器緊接著推送一次 `game: null` 的 `state`（並將 `stack == 0` 的玩家退回旁觀者），房間隨即進入可開下一局狀態。

### 4.3 `chat`（房間聊天廣播給全員，含旁觀者）

```json
{
  "type": "chat",
  "seat": 1,
  "name": "Alice",
  "text": "nice hand!",
  "ts": 1766027500000
}
```

- `ts`：伺服器端 Unix 毫秒時間戳。

### 4.4 `ack`（RPC 成功回執，僅回給發起連線）

```json
{ "type": "ack", "req_id": "1" }
```

### 4.5 `error`（RPC 失敗錯誤，僅回給發起連線）

```json
{
  "type": "error",
  "req_id": "1",
  "code": "NAME_TAKEN",
  "message": "Name 'Alice' is already taken in this room"
}
```

| `code` | 觸發條件 |
| :--- | :--- |
| `INVALID_MESSAGE` | JSON 格式錯誤或缺少必要欄位 |
| `NAME_TAKEN` | `join` 的名字與房內現有玩家重複 |
| `INVALID_STACK` | `join` 的初始籌碼非正整數 |
| `ALREADY_SEATED` | 已在座位上重複呼叫 `join` |
| `NOT_SEATED` | 旁觀者嘗試呼叫 `leave` / `start` / `fold` / `commit` / `chat` |
| `NOT_ENOUGH_PLAYERS` | 呼叫 `start` 時有效玩家不足 2 人 |
| `GAME_IN_PROGRESS` | 對局進行中重複呼叫 `start` |
| `GAME_NOT_STARTED` | 未開局時呼叫 `fold` / `commit` |
| `NOT_YOUR_TURN` | 未輪到自己行動時呼叫 `fold` / `commit` |
| `INVALID_SEQUENCE` | `sequence` 與當前行動序號不符 |
| `INVALID_AMOUNT` | `commit` 金額小於跟注額、未達最小加注額或超過持有籌碼 |
| `INVALID_CHAT` | `chat` 內容為空或超過 200 字元 |

