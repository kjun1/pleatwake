extends "res://dev/ui_smoke.gd"
## Exercise an independently assembled catalog through the ordinary picker and chart.

func _play() -> void:
	while not game.online: await process_frame
	_key(KEY_N)
	var picker = game.journey.get_node("%Loadouts")
	var kit: int = picker.options.find_custom(func(item): return item.id == "weaver")
	var chart: int = picker.runs.find_custom(func(item): return item.id == "test_pass")
	if kit < 0 or chart < 0:
		_fail("Missing extension in the crew or chart picker.")
		return
	picker.select(kit)
	picker.get_node("%Chart").select(chart + 1)
	await _click(picker.get_node("%Depart"))
	await _drain()
	if game.state.hero_id != "weaver" or game.state.run_id != "test_pass" or game.state.deck.size() != 2:
		_fail("The selected extension did not start with its own deck.")
		return
	# Replace one inherited service scene without changing the router or its script.
	var visit = game.journey.get_node("%Visit")
	visit.scenes["shop"] = preload("res://dev/test_shop.tscn")
	if not await _travel("thread_market"): return
	if visit.screen.name != "TestShop":
		_fail("The replacement shop was not instantiated.")
		return
	if not await _visit("leave_market"): return
	if not await _travel("test_front"): return
	if game.state.stage_id != "test_stage" or game.state.enemy_id != "test_foe" or game.panel.arena.get_node("%Enemy").actor_id != "heron":
		_fail("The authored stage, enemy or replacement rig was lost.")
		return
	for i in 2: await _act(KEY_SPACE)
	if "needle" not in game.state.charged_relics or game.state.enemy_hp != 9:
		_fail("The new relic did not bank on the first four tiles.")
		return
	for i in 2: await _act(KEY_SPACE)
	while game.panel.arena.ending(): await process_frame
	if game.state.phase != "won" or not seen.has("needle") or game._page() != "results":
		_fail("The second clear did not spend the new relic and finish the run.")
		return
	print("Extension OK: crew, deck, route, shop scene, stage, enemy rig and relic victory")
	game.audio.stop_all()
	await create_timer(.25).timeout
	quit()
