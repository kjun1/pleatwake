extends RefCounted
## One player's pending actions and gravity clock. The server decides legality.

const PERIOD := 0.1
const REPEAT_DELAY := 0.17
const REPEAT_INTERVAL := 0.065
const BUFFER_LIMIT := 3

var actions: Array[Dictionary] = []
var elapsed := 0.0
var held := {}
var last_was_wait := false

func clear_piece() -> void:
	actions.clear()
	held.clear()

func pause() -> void:
	clear_piece()
	elapsed = 0.0

func release(action: String) -> void:
	held.erase(action)
	actions = actions.filter(func(item): return not (item.repeat and item.action == action))

func hold(action: String) -> bool:
	if action in held: return false
	if action == "left": release("right")
	if action == "right": release("left")
	held[action] = REPEAT_DELAY
	return true

func advance(delta: float) -> Array[String]:
	# Preserve a fractional frame but never build up a backlog of gravity ticks.
	if elapsed < PERIOD:
		elapsed = PERIOD if delta >= PERIOD else minf(elapsed + delta, PERIOD + .025)
	var repeats: Array[String] = []
	for action in held.keys():
		held[action] -= delta
		if held[action] <= 0:
			held[action] = REPEAT_INTERVAL
			repeats.append(action)
	return repeats

func enqueue(action: String, piece_id: int, automatic: bool, eligible: bool) -> void:
	if automatic:
		if actions.any(func(item): return item.action == action): return
	else:
		# Manual presses supersede unsent repeats, even while awaiting a reply.
		actions = actions.filter(func(item): return not item.repeat)
	if actions.size() < BUFFER_LIMIT and eligible:
		actions.append({"id": piece_id, "action": action, "repeat": automatic})

func take(piece_id: int, legal: Array) -> String:
	while not actions.is_empty() and (actions.front().id != piece_id or actions.front().action not in legal):
		actions.pop_front()
	if elapsed >= PERIOD and (actions.is_empty() or not last_was_wait):
		return "wait"
	return "" if actions.is_empty() else str(actions.pop_front().action)

func sent(action: String) -> void:
	last_was_wait = action == "wait"
	if last_was_wait: elapsed -= PERIOD
