# Client -> Server:

```text
+[O] : exactly one variant per message, meaning {"CreateRoom": null} allowed but {"CreateRoom": null, "StartGame": null} not allowed
  +[N] CreateRoom : payload is null, {"CreateRoom": null}
  +[O] JoinRoom
  | +[I] id : room id
  | +[S] token : session token, any value if new join (don't think you can pick the specific random number assigned to other people)
  +[O] UpdateGameRule
  | +[O] update : all fields optional
  |   +[I] initial_stack : [optional]
  |   +[I] big_blind : [optional]
  |   +[I] small_blind : [optional]
  +[N] StartGame : payload is null
  +[O] Fold
  | +[I] sequence : turn sequence
  +[O] Bet
    +[I] sequence : turn sequence
    +[I] amount : total chips to commit so far in the full round, the lifetime of a Deck or a Hand, not the usual betting round(!!!); my current bet to Check, table bet to Call, any number greater than table bet to Raise, my total bet to All In
```

## Examples

`{"CreateRoom": null}`

`{"JoinRoom": {"id": 1, "token": "sOmeRAnDomsTR"}}`

`{"UpdateGameRule": {"update": {"big_blind": 20}}}`

`{"StartGame": null}`

`{"Fold": {"sequence": 114}}`

`{"Bet": {"sequence": 514, "amount": 40}}`

# Server -> Client

```text
+[O] : exactly one variant per message
  +[O] RoomCreated
  | +[I] id : room id
  +[O] RoomJoined
  | +[S] token : session token, save it and pass it to JoinRoom next time if lost connection; may differ from the input value
  +[O] GameRuleUpdated : will sent right after RoomJoined, to sync the rule
  | +[O] rule : full game rule
  |   +[I] initial_stack
  |   +[I] big_blind
  |   +[I] small_blind
  +[N] GameStarted : payload is null
  +[N] GameUpdated : currently null, will change in the future version (eg contain the turn sequence); will sent right after GameStarted
  +[N] GameEnded : currently null, will change in the future version
  +[O] Error
    +[O] error : ServerErrorMessage, exactly one variant; currently only one value, will change in the future version
      +[S] InvalidArgument : error description, {"InvalidArgument": "..."}
```

## Examples

`{"RoomCreated": {"id": 1}}`

`{"RoomJoined": {"token": "sOmeRAnDomsTR"}}`

`{"GameRuleUpdated": {"rule": {"initial_stack": 1000, "big_blind": 20, "small_blind": 5}}}`

`{"GameStarted": null}`

`{"GameUpdated": null}`

`{"GameEnded": null}`

`{"Error": {"error": {"InvalidArgument": "big_blind must be positive"}}}`
