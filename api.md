# WebSocket
## Client message (json)
```text
+[O]
  +[S] type
  IF type == "authentication", exactly one of:
  +[S] name: your user name, if first join
  +[S] token: session token, if rejoin
```
## Server message (json)
```text
+[O]
  +[S] type
  IF type == "authentication":
  +[S] token : session token, use it in RPC
  IF type == "authentication_failed":
  +[S] reason
  IF type == "room_players":
  +[L] players
    +[O]
      +[S] name
      +[S] role : one of 'Administrator' / 'Player' / 'Spectator'
  IF type == "game_rule":
  +[O] game_rule
    +[N] initial_stack
    +[N] big_blind
    +[N] small_blind
  IF type == "round_state":
  +[O] round_state
    +[L] players
      +[O]
        +[S] name
        +[S] state : one of 'Active', 'Folded', 'Committed'
        +[N] stack
        +[N] commitment
        +[N] seat
    +[N] commitment : the current table commitment
    +[N] raise : the min raise, valid raise should >= commitment + raise
  +[O] player_state
    +[L] cards : first two cards are the hole cards, the others are table cards; folded players & spectator len 0, active player len [2,7]
      +[O]
        +[S] suit : one of 'Club', 'Diamond', 'Heart', 'Spade'
        +[N] rank : 2 ~ 14, where 11 ~ 14 = J Q K A
    +[N] stack
    +[N] commitment
    +[N] seat
    +[N] sequence : >0 if this player needs to action
  IF type == "round_result":
  +[O] round_result
    +[L] players
      +[O]
        +[S] name
        +[L] cards : first two cards are the hole cards, the others are table cards; folded players & spectator len 0, active player len [2,7]
          +[O]
            +[S] suit : one of 'Club', 'Diamond', 'Heart', 'Spade'
            +[N] rank : 2 ~ 14, where 11 ~ 14 = J Q K A
        +[N] stack
        +[N] seat
```
# Remote Procedure Call (RPC)
## Join room
`POST /room/<id>/join`
### Request body (json)
```text
+[O]
  +[S] token
```
### Response 200 (json)
```text
+[O]
  +[L] player_list
    +[O]
      +[S] name
      +[S] role : one of 'Administrator' / 'Player' / 'Spectator'
  +[O] game_rule
    +[N] initial_stack
    +[N] big_blind
    +[N] small_blind
```
## Quit room
`POST /room/<id>/quit`
### Request body (json)
```text
+[O]
  +[S] token
```
### Response 200 (json)
```text
+[O]
  +[L] player_list
    +[O]
      +[S] name
  +[O] game_rule
    +[N] initial_stack
    +[N] big_blind
    +[N] small_blind
```
## Update Game Rule
`POST /room/<id>/rule`
### Request body (json)
```text
+[O]
  +[S] token
  +[O] game_rule
    +[N] initial_stack [optional]
    +[N] big_blind [optional]
    +[N] small_blind [optional]
```
### Response 200 (empty)
## Start Game
`POST /room/<id>/start`
### Request body (json)
```text
+[O]
  +[S] token
```
### Response 200 (empty)
## In game action :: Fold
`POST /room/<id>/fold`
### Request body (json)
```text
+[O]
  +[S] token
  +[N] sequence
```
### Response 200 (empty)
## In game action :: Commit
`POST /room/<id>/commit`
### Request body (json)
```text
+[O]
  +[S] token
  +[N] sequence
  +[N] amount : total chips to commit so far in the full round, the lifetime of a Deck or a Hand, not the usual betting round(!!!); my current bet to Check, table bet to Call, any number greater than table bet to Raise, my total bet to All In; the purpose is to simplify the api and logic, only need different text when displaying, because Call is identical to Check and the difference between Call and Raise is tiny
```
### Response 200 (empty)
## Error responses
### Response 400 Bad Request (text)
- Serde json failed to parse
### Response 401 Unauthorized (text)
- Unknown token
### Response 403 Forbidden (text)
- Calling room method before joining it
- Calling `rule` or `start`, but not the room owner
- Calling `rule` or `start`, but game already started
### Response 404 Not Fount (text)
- Calling undefined room method
### Response 409 Conflict (text)
- Calling `fold` or `commit` with incorrect `sequence`
- Calling `commit` with incorrect `amount`
