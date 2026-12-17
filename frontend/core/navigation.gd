extends RefCounted
## Map an acknowledged phase and transient overlays to screen and music choices.

static func page(menu: String, phase: String, ending: bool) -> String:
	if not menu.is_empty(): return menu
	match phase:
		"map": return "map"
		"rest", "shop", "event": return "visit"
		"won", "lost": return "battle" if ending else "results"
	return "battle"

static func music(engaged: bool, state: Dictionary, ending: bool) -> String:
	if not engaged: return "title"
	var phase := str(state.get("phase", "map"))
	match phase:
		"playing":
			var node := preload("res://journey/route_art.gd").location(state)
			return "boss" if node.get("kind") == "boss" else "battle"
		"reward": return "battle" if ending else "camp"
		"won": return "battle" if ending else "victory"
		"lost": return "defeat"
	return phase
